pub mod boss;
pub mod member;

pub use boss::Boss;
pub use member::{Member, Role};

use std::collections::{HashMap, HashSet};

#[derive(Debug, PartialEq)]
pub struct Mob {
    pub name: String,
    pub boss: Boss,
    pub members: HashMap<String, Member>,
    pub cities: HashSet<String>,
    pub wealth: u64,
}

impl Mob {
    pub fn new(name: String, boss: Boss) -> Mob {
        Mob {
            name,
            boss,
            members: HashMap::new(),
            cities: HashSet::new(),
            wealth: 0,
        }
    }

    pub fn recruit(&mut self, member_info: (&str, u32)) {
        let (name, age) = member_info;
        let member = Member::new(age);
        self.members.insert(name.to_string(), member);
    }

    pub fn calculate_power(&self) -> u32 {
        self.members.values().map(|member| member.role.combat_value()).sum()
    }

    pub fn attack(&mut self, other: &mut Mob) {
        let self_power = self.calculate_power();
        let other_power = other.calculate_power();
        
        let (loser, winner) = if self_power > other_power {
            (other, self)
        } else {
            // In case of draw, attacker loses
            (self, other)
        };

        // Remove youngest member(s) from the loser
        if !loser.members.is_empty() {
            let min_age = loser.members.values().map(|member| member.age).min().unwrap();
            let youngest_names: Vec<String> = loser.members
                .iter()
                .filter(|(_, member)| member.age == min_age)
                .map(|(name, _)| name.clone())
                .collect();
            
            for name in youngest_names {
                loser.members.remove(&name);
            }

            // If loser has no members left, winner takes cities and wealth
            if loser.members.is_empty() {
                winner.wealth += loser.wealth;
                loser.wealth = 0;
                
                for city in loser.cities.drain() {
                    winner.cities.insert(city);
                }
            }
        }
    }

    pub fn steal(&mut self, target: &mut Mob, amount: u64) {
        let stolen_amount = amount.min(target.wealth);
        target.wealth -= stolen_amount;
        self.wealth += stolen_amount;
    }

    pub fn conquer_city(&mut self, mobs: &[&Mob], city_name: String) {
        // Check if any other mob already has this city
        let city_taken = mobs.iter().any(|mob| mob.cities.contains(&city_name));
        
        if !city_taken {
            self.cities.insert(city_name);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_boss_creation() {
        let boss = Boss::new("Don Corleone", 60);
        assert_eq!(boss.name, "Don Corleone");
        assert_eq!(boss.age, 60);
    }

    #[test]
    fn test_member_creation_and_promotion() {
        let mut member = Member::new(25);
        assert_eq!(member.role, Role::Associate);
        assert_eq!(member.age, 25);

        member.get_promotion();
        assert_eq!(member.role, Role::Soldier);

        member.get_promotion();
        assert_eq!(member.role, Role::Caporegime);

        member.get_promotion();
        assert_eq!(member.role, Role::Underboss);
    }

    #[test]
    #[should_panic(expected = "Cannot promote Underboss")]
    fn test_underboss_promotion_panic() {
        let mut member = Member::new(25);
        member.role = Role::Underboss;
        member.get_promotion();
    }

    #[test]
    fn test_mob_creation_and_recruit() {
        let boss = Boss::new("Tony Soprano", 45);
        let mut mob = Mob::new("Soprano Family".to_string(), boss);
        
        mob.recruit(("Paulie", 50));
        mob.recruit(("Christopher", 28));
        
        assert_eq!(mob.members.len(), 2);
        assert!(mob.members.contains_key("Paulie"));
        assert!(mob.members.contains_key("Christopher"));
        assert_eq!(mob.members["Paulie"].age, 50);
        assert_eq!(mob.members["Christopher"].age, 28);
        assert_eq!(mob.members["Paulie"].role, Role::Associate);
    }

    #[test]
    fn test_power_calculation() {
        let boss = Boss::new("Tony Soprano", 45);
        let mut mob = Mob::new("Soprano Family".to_string(), boss);
        
        mob.recruit(("Paulie", 50));
        mob.members.get_mut("Paulie").unwrap().role = Role::Soldier;
        
        mob.recruit(("Christopher", 28));
        mob.members.get_mut("Christopher").unwrap().role = Role::Associate;
        
        assert_eq!(mob.calculate_power(), 3); // 2 + 1
    }

    #[test]
    fn test_attack() {
        let boss1 = Boss::new("Tony", 45);
        let mut mob1 = Mob::new("Soprano".to_string(), boss1);
        mob1.recruit(("Paulie", 50));
        mob1.recruit(("Silvio", 45));
        mob1.members.get_mut("Paulie").unwrap().role = Role::Soldier;
        mob1.members.get_mut("Silvio").unwrap().role = Role::Caporegime;

        let boss2 = Boss::new("Phil", 60);
        let mut mob2 = Mob::new("Lupertazzi".to_string(), boss2);
        mob2.recruit(("Gerry", 35));
        mob2.members.get_mut("Gerry").unwrap().role = Role::Associate;

        let initial_mob1_members = mob1.members.len();
        let initial_mob2_members = mob2.members.len();

        mob1.attack(&mut mob2);

        // mob1 has power 5 (2+3), mob2 has power 1, so mob2 should lose members
        assert_eq!(mob1.members.len(), initial_mob1_members);
        assert!(mob2.members.len() < initial_mob2_members);
    }

    #[test]
    fn test_steal() {
        let boss1 = Boss::new("Tony", 45);
        let mut mob1 = Mob::new("Soprano".to_string(), boss1);
        mob1.wealth = 1000;

        let boss2 = Boss::new("Phil", 60);
        let mut mob2 = Mob::new("Lupertazzi".to_string(), boss2);
        mob2.wealth = 500;

        mob1.steal(&mut mob2, 300);

        assert_eq!(mob1.wealth, 1300);
        assert_eq!(mob2.wealth, 200);
    }

    #[test]
    fn test_steal_more_than_available() {
        let boss1 = Boss::new("Tony", 45);
        let mut mob1 = Mob::new("Soprano".to_string(), boss1);
        mob1.wealth = 1000;

        let boss2 = Boss::new("Phil", 60);
        let mut mob2 = Mob::new("Lupertazzi".to_string(), boss2);
        mob2.wealth = 100;

        mob1.steal(&mut mob2, 300);

        assert_eq!(mob1.wealth, 1100);
        assert_eq!(mob2.wealth, 0);
    }

    #[test]
    fn test_conquer_city() {
        let boss1 = Boss::new("Tony", 45);
        let mut mob1 = Mob::new("Soprano".to_string(), boss1);

        let boss2 = Boss::new("Phil", 60);
        let mob2 = Mob::new("Lupertazzi".to_string(), boss2);

        let mobs = vec![&mob2];
        mob1.conquer_city(&mobs, "Newark".to_string());

        assert!(mob1.cities.contains("Newark"));
    }

    #[test]
    fn test_conquer_city_already_taken() {
        let boss1 = Boss::new("Tony", 45);
        let mut mob1 = Mob::new("Soprano".to_string(), boss1);

        let boss2 = Boss::new("Phil", 60);
        let mut mob2 = Mob::new("Lupertazzi".to_string(), boss2);
        mob2.cities.insert("Newark".to_string());

        let mobs = vec![&mob2];
        mob1.conquer_city(&mobs, "Newark".to_string());

        assert!(!mob1.cities.contains("Newark"));
    }

    #[test]
    fn test_attack_with_total_defeat() {
        let boss1 = Boss::new("Tony", 45);
        let mut mob1 = Mob::new("Soprano".to_string(), boss1);
        mob1.recruit(("Paulie", 50));
        mob1.members.get_mut("Paulie").unwrap().role = Role::Underboss;
        mob1.wealth = 1000;

        let boss2 = Boss::new("Phil", 60);
        let mut mob2 = Mob::new("Lupertazzi".to_string(), boss2);
        mob2.recruit(("Gerry", 35));
        mob2.wealth = 500;
        mob2.cities.insert("Brooklyn".to_string());

        mob1.attack(&mut mob2);

        // mob2 should be completely defeated
        assert_eq!(mob2.members.len(), 0);
        assert_eq!(mob2.wealth, 0);
        assert!(!mob2.cities.contains("Brooklyn"));
        assert!(mob1.cities.contains("Brooklyn"));
        assert_eq!(mob1.wealth, 1500);
    }
}
