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
