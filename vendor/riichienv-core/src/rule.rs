// Modified by Orbit AI from smly/RiichiEnv 0.4.8 (Apache-2.0). Standalone Rust subset.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct GameRule {
    pub allows_ron_on_ankan_for_kokushi_musou: bool,
    pub is_kokushi_musou_13machi_double: bool,
    pub is_suuankou_tanki_double: bool,
    pub is_junsei_chuurenpoutou_double: bool,
    pub is_daisuushii_double: bool,
    pub yakuman_pao_is_liability_only: bool,
    pub sanchaho_is_draw: bool,
    pub atamahane: bool,
    pub abortive_draws_enabled: bool,
    pub tobi_ends_game: bool,
    pub agariyame_enabled: bool,
    pub sudden_death_enabled: bool,
    pub nagashi_mangan_enabled: bool,
    pub counted_yakuman_enabled: bool,
    pub double_wind_pair_fu: bool,
    pub kiriage_mangan_enabled: bool,
    pub kan_dora_immediate: bool,
    pub allow_no_draw_riichi: bool,
    #[serde(default)]
    pub allow_riichi_below_1000: bool,
    #[serde(default)]
    pub sanma_kita_ron_kokushi_only: bool,
    #[serde(default)]
    pub sanma_kita_suppresses_rinshan: bool,
    #[serde(default)]
    pub sanma_post_riichi_kita_drawn_only: bool,
    #[serde(default)]
    pub sanma_kita_breaks_ippatsu_before_ron: bool,

    pub kuikae_forbidden: bool,
}

impl Default for GameRule {
    fn default() -> Self {
        Self::default_tenhou()
    }
}

impl GameRule {
    pub fn default_tenhou() -> Self {
        Self {
            allows_ron_on_ankan_for_kokushi_musou: false,
            is_kokushi_musou_13machi_double: false,
            is_suuankou_tanki_double: false,
            is_junsei_chuurenpoutou_double: false,
            is_daisuushii_double: false,
            yakuman_pao_is_liability_only: false,

            sanchaho_is_draw: true,
            atamahane: false,
            abortive_draws_enabled: true,
            tobi_ends_game: true,
            agariyame_enabled: true,
            sudden_death_enabled: true,
            nagashi_mangan_enabled: true,
            counted_yakuman_enabled: true,
            double_wind_pair_fu: true,
            kiriage_mangan_enabled: false,
            kan_dora_immediate: false,
            allow_no_draw_riichi: false,
            allow_riichi_below_1000: false,
            sanma_kita_ron_kokushi_only: false,
            sanma_kita_suppresses_rinshan: false,
            sanma_post_riichi_kita_drawn_only: false,
            sanma_kita_breaks_ippatsu_before_ron: false,

            kuikae_forbidden: true,
        }
    }

    pub fn default_mjsoul() -> Self {
        Self {
            allows_ron_on_ankan_for_kokushi_musou: true,
            is_kokushi_musou_13machi_double: true,
            is_suuankou_tanki_double: true,
            is_junsei_chuurenpoutou_double: true,
            is_daisuushii_double: true,
            yakuman_pao_is_liability_only: true,

            sanchaho_is_draw: false,
            atamahane: false,
            abortive_draws_enabled: true,
            tobi_ends_game: true,
            agariyame_enabled: true,
            sudden_death_enabled: true,
            nagashi_mangan_enabled: true,
            counted_yakuman_enabled: true,
            double_wind_pair_fu: true,
            kiriage_mangan_enabled: false,
            kan_dora_immediate: false,
            allow_no_draw_riichi: false,
            allow_riichi_below_1000: false,
            sanma_kita_ron_kokushi_only: false,
            sanma_kita_suppresses_rinshan: false,
            sanma_post_riichi_kita_drawn_only: false,
            sanma_kita_breaks_ippatsu_before_ron: false,

            kuikae_forbidden: true,
        }
    }

    /// M.LEAGUE official four-player rules used by the iOS product.
    ///
    /// Important differences from the legacy Tenhou profile are head-bump
    /// ron resolution, no abortive draws or bankruptcy finish, no agariyame
    /// or west-round sudden death, sanbaiman for non-yakuman 13+ han, and
    /// two fu for a double-wind pair.
    pub fn default_mleague() -> Self {
        Self {
            allows_ron_on_ankan_for_kokushi_musou: false,
            is_kokushi_musou_13machi_double: false,
            is_suuankou_tanki_double: false,
            is_junsei_chuurenpoutou_double: false,
            is_daisuushii_double: false,
            yakuman_pao_is_liability_only: true,
            sanchaho_is_draw: false,
            atamahane: true,
            abortive_draws_enabled: false,
            tobi_ends_game: false,
            agariyame_enabled: false,
            sudden_death_enabled: false,
            nagashi_mangan_enabled: false,
            counted_yakuman_enabled: false,
            double_wind_pair_fu: false,
            kiriage_mangan_enabled: true,
            kan_dora_immediate: true,
            allow_no_draw_riichi: true,
            allow_riichi_below_1000: true,
            sanma_kita_ron_kokushi_only: false,
            sanma_kita_suppresses_rinshan: false,
            sanma_post_riichi_kita_drawn_only: false,
            sanma_kita_breaks_ippatsu_before_ron: false,
            kuikae_forbidden: true,
        }
    }

    /// Product rules used by RIICHI ORBIT.
    ///
    /// The match flow follows the competition-oriented
    /// M.LEAGUE profile, while counted yakuman and the four named double-yakuman patterns remain
    /// explicit product differences.
    pub fn default_riichi_orbit() -> Self {
        let mut rule = Self::default_mleague();
        rule.counted_yakuman_enabled = true;
        rule.is_kokushi_musou_13machi_double = true;
        rule.is_suuankou_tanki_double = true;
        rule.is_junsei_chuurenpoutou_double = true;
        rule.is_daisuushii_double = true;
        rule
    }

    /// Three-player product rules used by RIICHI ORBIT.
    ///
    /// This profile keeps the four-player product's competition-oriented
    /// match flow, requires a full 1,000 points for riichi, and applies the
    /// product-specific restrictions around extracting North tiles.
    pub fn default_riichi_orbit_sanma() -> Self {
        let mut rule = Self::default_riichi_orbit();
        rule.allow_riichi_below_1000 = false;
        rule.sanma_kita_ron_kokushi_only = true;
        rule.sanma_kita_suppresses_rinshan = true;
        rule.sanma_post_riichi_kita_drawn_only = true;
        rule.sanma_kita_breaks_ippatsu_before_ron = true;
        rule
    }

    pub fn can_declare_riichi_with_score(&self, score: i32) -> bool {
        self.allow_riichi_below_1000 || score >= 1000
    }
}
