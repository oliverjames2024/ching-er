//! Root UI state. M2 holds only what the theme and the components scene need; later milestones
//! grow this to the full `Ui` of ARCHITECTURE §3.

use iching::CastMethod;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Appearance {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AnimationSpeed {
    Relaxed,
    #[default]
    Normal,
    Brisk,
}

impl AnimationSpeed {
    /// Spring durations are divided by this.
    pub fn factor(self) -> f32 {
        match self {
            AnimationSpeed::Relaxed => 0.75,
            AnimationSpeed::Normal => 1.0,
            AnimationSpeed::Brisk => 1.5,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextSize {
    Small,
    #[default]
    Medium,
    Large,
}

/// User settings (SPEC §7).
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub appearance: Appearance,
    pub method: CastMethod,
    pub animation: AnimationSpeed,
    pub emphasis: bool,
    pub text_size: TextSize,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            appearance: Appearance::System,
            method: CastMethod::ThreeCoins,
            animation: AnimationSpeed::Normal,
            emphasis: true,
            text_size: TextSize::Medium,
        }
    }
}

#[derive(Default)]
pub struct Ui {
    pub settings: Settings,
}
