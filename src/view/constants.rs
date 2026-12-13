pub mod colors {
    use freya::prelude::Color;

    pub const BONUS_COLOR: Color = Color::from_rgb(80, 200, 100);
    pub const MALUS_COLOR: Color = Color::from_rgb(200, 80, 80);
    pub const NEUTRAL_COLOR: Color = Color::from_rgb(200, 200, 80);
}

pub mod icons {
    use freya::icons::lucide;
    use freya::prelude::Bytes;

    pub fn label_icon() -> Bytes {
        lucide::tags()
    }

    pub fn turn_number_icon() -> Bytes {
        lucide::hourglass()
    }

    pub fn remaining_turn_icon() -> Bytes {
        lucide::clock()
    }

    pub fn bonus_icon() -> Bytes {
        lucide::circle_plus()
    }

    pub fn malus_icon() -> Bytes {
        lucide::diamond_minus()
    }

    pub fn neutral_icon() -> Bytes {
        lucide::triangle()
    }

    pub fn validate_icon() -> Bytes {
        lucide::plus()
    }

    pub fn close_icon() -> Bytes {
        lucide::x()
    }

    pub fn add_entity_icon() -> Bytes {
        lucide::user_plus()
    }

    pub fn sort_entities_icon() -> Bytes {
        lucide::arrow_down_wide_narrow()
    }

    pub fn prev_entity_icon() -> Bytes {
        lucide::arrow_big_left()
    }

    pub fn next_entity_icon() -> Bytes {
        lucide::arrow_big_right()
    }

    pub fn init_icon() -> Bytes {
        lucide::fast_forward()
    }

    pub fn health_icon() -> Bytes {
        lucide::heart()
    }

    pub fn any_effect_icon() -> Bytes {
        lucide::diff()
    }

    pub fn consult_icon() -> Bytes {
        lucide::eye()
    }

    pub fn edit_health_icon() -> Bytes {
        lucide::heart()
    }

    pub fn reset_game_icon() -> Bytes {
        lucide::trash()
    }
}
