use crate::weapon::weapons::prelude::*;

pub struct TorrentsOfSpringEffect {
    pub attuned_measure_rate: f64,
}

impl<A: Attribute> WeaponEffect<A> for TorrentsOfSpringEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        let refine = data.refine as f64;

        // 攻击力提升 16%-32%（对应资料参数 params[2] = 0.12 + 0.04 * refine），
        // 装备者处于后台时依然生效，故直接作用于装备者。
        attribute.add_atk_percentage("春潮被动", 0.12 + 0.04 * refine);

        // 「侍者的律准」：装备者元素类型为雷元素的攻击命中敌人时获得，持续15秒，
        // 队伍中当前场上角色造成的星超导反应伤害提升 20%-40%（0.15 + 0.05 * refine）。
        attribute.set_value_to_s(
            CharacterSelector::select_onfield(attribute),
            AttributeType::Invisible(InvisibleAttributeType::new_reaction(
                AttributeVariableType::ReactionEnhance,
                ReactionType::StellarConduct,
            )),
            "春潮被动·侍者的律准",
            0.15 + 0.05 * refine,
        );

        // 「侍者的律准」存在期间，装备者触发星超导反应或视为造成星超导反应伤害的攻击命中敌人时，
        // 效果获得强化：装备者攻击力进一步提升 16%-32%（0.12 + 0.04 * refine），且队伍中当前场上角色造成的
        // 星超导反应伤害进一步提升 20%-40%（0.15 + 0.05 * refine）。
        // 强化状态的覆盖率取决于装备者雷元素攻击与星超导反应的触发频率，
        // 以「强化覆盖率」配置项近似其生效时间占比（0~1，默认 1.0 表示全程覆盖）。
        if self.attuned_measure_rate > 0.0 {
            let rate = self.attuned_measure_rate;

            // 强化：装备者的攻击力进一步提升。
            attribute.add_atk_percentage("春潮被动·强化", (0.12 + 0.04 * refine) * rate);

            // 强化：队伍中当前场上角色造成的星超导反应伤害进一步提升。
            attribute.set_value_to_s(
                CharacterSelector::select_onfield(attribute),
                AttributeType::Invisible(InvisibleAttributeType::new_reaction(
                    AttributeVariableType::ReactionEnhance,
                    ReactionType::StellarConduct,
                )),
                "春潮被动·侍者的律准强化",
                (0.15 + 0.05 * refine) * rate,
            );
        }
    }
}

pub struct TorrentsOfSpring;

impl WeaponTrait for TorrentsOfSpring {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::TorrentsOfSpring,
        internal_name: "Claymore_TorrentsOfSpring",
        weapon_type: WeaponType::Claymore,
        weapon_sub_stat: Some(WeaponSubStatFamily::ATK36),
        weapon_base: WeaponBaseATKFamily::ATK741,
        star: 5,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(crate::common::i18n::locale!(
            zh_cn: "装备者的攻击力提升 <span style=\"color: #409EFF;\">16%-20%-24%-28%-32%</span> 。装备者元素类型为雷元素的攻击命中敌人时，将获得「侍者的律准」，持续15秒：队伍中当前场上角色造成的星超导反应伤害提升 <span style=\"color: #409EFF;\">20%-25%-30%-35%-40%</span> 。效果持续期间，装备者触发星超导反应或视为造成星超导反应伤害的攻击命中敌人时，上述效果将获得强化：装备者的攻击力进一步提升 <span style=\"color: #409EFF;\">16%-20%-24%-28%-32%</span> ，且队伍中当前场上角色造成的星超导反应伤害进一步提升 <span style=\"color: #409EFF;\">20%-25%-30%-35%-40%</span> 。装备者处于队伍后台时，依然能触发上述效果。",
            en: "The equipping character's ATK is increased by <span style=\"color: #409EFF;\">16%-20%-24%-28%-32%</span>. When the equipping character's Electro attacks hit opponents, they gain \"Attendant's Measure\" for 15s: The Stellar-Conduct reaction DMG dealt by your active character is increased by <span style=\"color: #409EFF;\">20%-25%-30%-35%-40%</span> . While this effect is active, hits from the equipping character's attacks that trigger Stellar-Conduct or are considered to deal Stellar-Conduct reaction DMG enhance the effect, granting the equipping character an additional <span style=\"color: #409EFF;\">16%-20%-24%-28%-32%</span> ATK and your active character an additional <span style=\"color: #409EFF;\">20%-25%-30%-35%-40%</span> Stellar-Conduct reaction DMG. These effects can be triggered even when the equipping character is off-field."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: crate::common::i18n::locale!(
            zh_cn: "春潮",
            en: "Torrents of Spring"
        )
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "attuned_measure_rate",
            title: locale!(zh_cn: "「侍者的律准」强化覆盖率", en: "\"Attendant's Measure\" Enhanced Uptime Ratio"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 },
        },
    ]);

    fn get_effect<A: Attribute>(character: &CharacterCommonData, config: &WeaponConfig) -> Option<Box<dyn WeaponEffect<A>>> {
        let attuned_measure_rate = match *config {
            WeaponConfig::TorrentsOfSpring { attuned_measure_rate } => attuned_measure_rate,
            _ => 0.0,
        };

        Some(Box::new(TorrentsOfSpringEffect {
            attuned_measure_rate,
        }))
    }
}
