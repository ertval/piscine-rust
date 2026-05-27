#[derive(Debug, Clone, PartialEq)]
pub struct Object {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ThrowObject {
    pub init_position: Object,
    pub init_velocity: Object,
    pub actual_position: Object,
    pub actual_velocity: Object,
    pub time: f32,
}

impl ThrowObject {
    pub fn new(init_position: Object, init_velocity: Object) -> ThrowObject {
        ThrowObject {
            init_position: init_position.clone(),
            init_velocity: init_velocity.clone(),
            actual_position: init_position,
            actual_velocity: init_velocity,
            time: 0.0,
        }
    }
}

impl Iterator for ThrowObject {
    type Item = ThrowObject;

    fn next(&mut self) -> Option<Self::Item> {
        let next_time = self.time + 1.0;
        let gravity = 9.8_f32;
        let round1 = |value: f32| (value * 10.0).round() / 10.0;

        let next_position = Object {
            x: round1(self.init_position.x + (self.init_velocity.x * next_time)),
            y: round1(
                self.init_position.y
                    + (self.init_velocity.y * next_time)
                    - (0.5 * gravity * next_time * next_time),
            ),
        };

        if next_position.y <= 0.0 {
            return None;
        }

        let next_velocity = Object {
            x: round1(self.init_velocity.x),
            y: round1(self.init_velocity.y - (gravity * next_time)),
        };

        self.actual_position = next_position;
        self.actual_velocity = next_velocity;
        self.time = next_time;

        Some(self.clone())
    }
}
