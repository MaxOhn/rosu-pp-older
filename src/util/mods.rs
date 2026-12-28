use rosu_pp::{
    model::mods::rosu_mods::{
        generated_mods::DifficultyAdjustCatch, GameMod, GameModIntermode, GameModsLegacy,
    },
    GameMods,
};

pub trait Mods {
    fn nf(&self) -> bool;
    fn ez(&self) -> bool;
    fn td(&self) -> bool;
    fn hd(&self) -> bool;
    fn hr(&self) -> bool;
    fn dt(&self) -> bool;
    fn rx(&self) -> bool;
    fn ht(&self) -> bool;
    fn fl(&self) -> bool;
    fn so(&self) -> bool;
    fn bl(&self) -> bool;
    fn tc(&self) -> bool;

    fn clock_rate(&self) -> f64;

    fn no_slider_head_acc(&self, lazer: bool) -> bool;

    fn reflection(&self) -> Reflection;
}

macro_rules! impl_mods_fn {
    ( $fn_name:ident, false ) => {
        fn $fn_name(&self) -> bool {
            false
        }
    };

    ( $fn_name:ident, $bits:expr ) => {
        fn $fn_name(&self) -> bool {
            *self & ($bits) != 0
        }
    };
}

impl Mods for u32 {
    impl_mods_fn!(nf, 1 << 0);
    impl_mods_fn!(ez, 1 << 1);
    impl_mods_fn!(td, 1 << 2);
    impl_mods_fn!(hd, 1 << 3);
    impl_mods_fn!(hr, 1 << 4);
    impl_mods_fn!(dt, 1 << 6);
    impl_mods_fn!(rx, 1 << 7);
    impl_mods_fn!(ht, 1 << 8);
    impl_mods_fn!(fl, 1 << 10);
    impl_mods_fn!(so, 1 << 12);
    impl_mods_fn!(bl, false);
    impl_mods_fn!(tc, false);

    fn clock_rate(&self) -> f64 {
        if self.dt() {
            1.5
        } else if self.ht() {
            0.75
        } else {
            1.0
        }
    }

    fn no_slider_head_acc(&self, lazer: bool) -> bool {
        !lazer
    }

    fn reflection(&self) -> Reflection {
        if self.hr() {
            Reflection::Vertical
        } else {
            Reflection::None
        }
    }
}

macro_rules! impl_has_mod {
    ( $( $fn:ident: $is_legacy:tt $name:ident, )* ) => {
        impl Mods for GameMods {
            $(
                fn $fn(&self) -> bool {
                    match self {
                        Self::Lazer(ref mods) => {
                            mods.contains_intermode(GameModIntermode::$name)
                        },
                        Self::Intermode(ref mods) => {
                            mods.contains(GameModIntermode::$name)
                        },
                        Self::Legacy(_mods) => {
                            impl_has_mod!(LEGACY $is_legacy $name _mods)
                        },
                    }
                }
            )*

            fn clock_rate(&self) -> f64 {
                match self {
                    Self::Lazer(ref mods) => mods
                        .iter()
                        .find_map(|m| {
                            let default = match m.intermode() {
                                GameModIntermode::DoubleTime | GameModIntermode::HalfTime => {
                                    return m.clock_rate()
                                }
                                GameModIntermode::Nightcore => 1.5,
                                GameModIntermode::Daycore => 0.75,
                                _ => return None,
                            };

                            Some(default * (m.clock_rate()? / default))
                        })
                        .unwrap_or(1.0),
                    Self::Intermode(ref mods) => mods.legacy_clock_rate(),
                    Self::Legacy(mods) => mods.clock_rate(),
                }
            }

            fn no_slider_head_acc(&self, lazer: bool) -> bool {
                match self {
                    Self::Lazer(ref mods) => mods
                        .iter()
                        .find_map(|m| match m {
                            GameMod::ClassicOsu(cl) => Some(cl.no_slider_head_accuracy.unwrap_or(true)),
                            _ => None,
                        })
                        .unwrap_or(!lazer),
                    Self::Intermode(ref mods) => mods.contains(GameModIntermode::Classic) || !lazer,
                    Self::Legacy(_) => !lazer,
                }
            }

            fn reflection(&self) -> Reflection {
                match self {
                    Self::Lazer(ref mods) => {
                        if mods.contains_intermode(GameModIntermode::HardRock) {
                            return Reflection::Vertical;
                        }

                        mods.iter()
                            .find_map(|m| match m {
                                GameMod::MirrorOsu(mr) => match mr.reflection.as_deref() {
                                    None => Some(Reflection::Horizontal),
                                    Some("1") => Some(Reflection::Vertical),
                                    Some("2") => Some(Reflection::Both),
                                    Some(_) => Some(Reflection::None),
                                },
                                GameMod::MirrorCatch(_) => Some(Reflection::Horizontal),
                                _ => None,
                            })
                            .unwrap_or(Reflection::None)
                    }
                    Self::Intermode(ref mods) => {
                        if mods.contains(GameModIntermode::HardRock) {
                            Reflection::Vertical
                        } else {
                            Reflection::None
                        }
                    }
                    Self::Legacy(mods) => {
                        if mods.contains(GameModsLegacy::HardRock) {
                            Reflection::Vertical
                        } else {
                            Reflection::None
                        }
                    }
                }
            }
        }
    };

    ( LEGACY + $name:ident $mods:ident ) => {
        $mods.contains(GameModsLegacy::$name)
    };

    ( LEGACY - $name:ident $mods:ident ) => {
        false
    };
}

impl_has_mod! {
    nf: + NoFail,
    ez: + Easy,
    td: + TouchDevice,
    hd: + Hidden,
    hr: + HardRock,
    dt: + DoubleTime,
    ht: + HalfTime,
    rx: + Relax,
    fl: + Flashlight,
    so: + SpunOut,
    bl: - Blinds,
    tc: - Traceable,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum Reflection {
    None,
    Vertical,
    Horizontal,
    Both,
}

macro_rules! define_has_mod {
    ( $( $fn:ident: $is_legacy:tt $name:ident [ $s:literal ], )* ) => {
        $( fn $fn(&self) -> bool; )*
    };
}

macro_rules! impl_has_mod {
    ( $( $fn:ident: $is_legacy:tt $name:ident [ $s:literal ], )* ) => {
        $(
            // workaround for <https://github.com/rust-lang/rust-analyzer/issues/8092>
            #[doc = "Check whether [`GameMods`] contain `"]
            #[doc = $s]
            #[doc = "`."]
            fn $fn(&self) -> bool {
                match self {
                    Self::Lazer(mods) => {
                        mods.contains_intermode(GameModIntermode::$name)
                    },
                    Self::Intermode(mods) => {
                        mods.contains(GameModIntermode::$name)
                    },
                    Self::Legacy(_mods) => {
                        impl_has_mod!(LEGACY $is_legacy $name _mods)
                    },
                }
            }
        )*
    };

    ( LEGACY + $name:ident $mods:ident ) => {
        $mods.contains(GameModsLegacy::$name)
    };

    ( LEGACY - $name:ident $mods:ident ) => {
        false
    };
}

pub(crate) trait GameModsExt {
    fn clock_rate(&self) -> f64;

    fn hardrock_offsets(&self) -> bool;

    fn no_slider_head_acc(&self, lazer: bool) -> bool;

    fn reflection(&self) -> Reflection;

    fn scroll_speed(&self) -> Option<f64>;

    fn random_seed(&self) -> Option<i32>;

    fn attraction_strength(&self) -> Option<f64>;

    fn deflate_start_scale(&self) -> Option<f64>;

    fn hd_only_fade_approach_circles(&self) -> bool;

    define_has_mod! {
        nf: + NoFail ["NoFail"],
        ez: + Easy ["Easy"],
        td: + TouchDevice ["TouchDevice"],
        hd: + Hidden ["Hidden"],
        hr: + HardRock ["HardRock"],
        rx: + Relax ["Relax"],
        fl: + Flashlight ["Flashlight"],
        so: + SpunOut ["SpunOut"],
        ap: + Autopilot ["Autopilot"],
        sv2: + ScoreV2 ["ScoreV2"],
        bl: - Blinds ["Blinds"],
        cl: - Classic ["Classic"],
        invert: - Invert ["Invert"],
        ho: - HoldOff ["HoldOff"],
        tc: - Traceable ["Traceable"],
    }
}

impl GameModsExt for GameMods {
    /// Returns the mods' clock rate.
    ///
    /// In case of variable clock rates like for `WindUp`, this will return
    /// `1.0`.
    fn clock_rate(&self) -> f64 {
        match self {
            GameMods::Lazer(ref mods) => mods
                .iter()
                .find_map(|m| {
                    let default = match m.intermode() {
                        GameModIntermode::DoubleTime | GameModIntermode::HalfTime => {
                            return m.clock_rate()
                        }
                        GameModIntermode::Nightcore => 1.5,
                        GameModIntermode::Daycore => 0.75,
                        _ => return None,
                    };

                    Some(default * (m.clock_rate()? / default))
                })
                .unwrap_or(1.0),
            GameMods::Intermode(ref mods) => mods.legacy_clock_rate(),
            GameMods::Legacy(mods) => mods.clock_rate(),
        }
    }

    /// Check whether the mods enable `hardrock_offsets`.
    fn hardrock_offsets(&self) -> bool {
        fn custom_hardrock_offsets(mods: &GameMods) -> Option<bool> {
            match mods {
                GameMods::Lazer(ref mods) => mods.iter().find_map(|gamemod| match gamemod {
                    GameMod::DifficultyAdjustCatch(DifficultyAdjustCatch {
                        hard_rock_offsets,
                        ..
                    }) => *hard_rock_offsets,
                    _ => None,
                }),
                GameMods::Intermode(_) | GameMods::Legacy(_) => None,
            }
        }

        custom_hardrock_offsets(self).unwrap_or_else(|| GameModsExt::hr(self))
    }

    fn no_slider_head_acc(&self, lazer: bool) -> bool {
        match self {
            Self::Lazer(mods) => mods
                .iter()
                .find_map(|m| match m {
                    GameMod::ClassicOsu(cl) => Some(cl.no_slider_head_accuracy.unwrap_or(true)),
                    _ => None,
                })
                .unwrap_or(!lazer),
            Self::Intermode(mods) => mods.contains(GameModIntermode::Classic) || !lazer,
            Self::Legacy(_) => !lazer,
        }
    }

    fn reflection(&self) -> Reflection {
        match self {
            Self::Lazer(ref mods) => mods
                .iter()
                .find_map(|m| match m {
                    GameMod::HardRockOsu(_) => Some(Reflection::Vertical),
                    GameMod::MirrorOsu(mr) => match mr.reflection.as_deref() {
                        None => Some(Reflection::Horizontal),
                        Some("1") => Some(Reflection::Vertical),
                        Some("2") => Some(Reflection::Both),
                        Some(_) => Some(Reflection::None),
                    },
                    GameMod::MirrorCatch(_) => Some(Reflection::Horizontal),
                    _ => None,
                })
                .unwrap_or(Reflection::None),
            Self::Intermode(ref mods) => {
                if mods.contains(GameModIntermode::HardRock) {
                    Reflection::Vertical
                } else {
                    Reflection::None
                }
            }
            Self::Legacy(mods) => {
                if mods.contains(GameModsLegacy::HardRock) {
                    Reflection::Vertical
                } else {
                    Reflection::None
                }
            }
        }
    }

    fn scroll_speed(&self) -> Option<f64> {
        let Self::Lazer(mods) = self else { return None };

        mods.iter()
            .find_map(|m| match m {
                GameMod::DifficultyAdjustTaiko(da) => Some(da.scroll_speed),
                _ => None,
            })
            .flatten()
    }

    fn random_seed(&self) -> Option<i32> {
        let Self::Lazer(mods) = self else { return None };

        mods.iter()
            .find_map(|m| match m {
                // `RandomOsu` is not implemented because it relies on
                // hitobjects' combo index which is never stored.
                GameMod::RandomTaiko(m) => m.seed,
                GameMod::RandomMania(m) => m.seed,
                _ => None,
            })
            .map(|seed| seed as i32)
    }

    fn attraction_strength(&self) -> Option<f64> {
        let Self::Lazer(mods) = self else { return None };

        mods.iter().find_map(|m| match m {
            GameMod::MagnetisedOsu(mg) => mg.attraction_strength,
            _ => None,
        })
    }

    fn deflate_start_scale(&self) -> Option<f64> {
        let Self::Lazer(mods) = self else { return None };

        mods.iter().find_map(|m| match m {
            GameMod::DeflateOsu(df) => df.start_scale,
            _ => None,
        })
    }

    fn hd_only_fade_approach_circles(&self) -> bool {
        let Self::Lazer(mods) = self else {
            return false;
        };

        mods.iter()
            .find_map(|m| match m {
                GameMod::HiddenOsu(hd) => hd.only_fade_approach_circles,
                _ => None,
            })
            .unwrap_or_default()
    }

    impl_has_mod! {
        nf: + NoFail ["NoFail"],
        ez: + Easy ["Easy"],
        td: + TouchDevice ["TouchDevice"],
        hd: + Hidden ["Hidden"],
        hr: + HardRock ["HardRock"],
        rx: + Relax ["Relax"],
        fl: + Flashlight ["Flashlight"],
        so: + SpunOut ["SpunOut"],
        ap: + Autopilot ["Autopilot"],
        sv2: + ScoreV2 ["ScoreV2"],
        bl: - Blinds ["Blinds"],
        cl: - Classic ["Classic"],
        invert: - Invert ["Invert"],
        ho: - HoldOff ["HoldOff"],
        tc: - Traceable ["Traceable"],
    }
}
