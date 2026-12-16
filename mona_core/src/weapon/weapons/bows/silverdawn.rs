use crate::weapon::weapons::prelude::*;

pub struct SilverdawnEffect {
    pub rate: f64,
}

impl<A: Attribute> WeaponEffect<A> for SilverdawnEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        let refine = data.refine as f64;

        // 「白冕的遗礼」：施放元素战技或元素爆发时获得，基础持续6秒；
        // 持续期间每次触发星烁反应或造成星烁反应伤害可延长3秒（每0.1秒至多一次，每次持续期间至多8次，
        // 即至多延长24秒）。覆盖率取决于技能与星烁反应的触发频率，
        // 以「覆盖率」配置项近似其生效时间占比（0~1，默认 1.0 表示全程覆盖）。
        if self.rate > 0.0 {
            let value = (0.28 + 0.12 * refine) * self.rate;

            // 攻击力提升。
            attribute.add_atk_percentage("银昼被动", value);

            // 星烁反应（星烁反应包含星超导与星扩散）伤害的暴击伤害提升。
            attribute.set_value_to_t(AttributeType::Invisible(InvisibleAttributeType::new_reaction(
                AttributeVariableType::CriticalDamage,
                ReactionType::StellarConduct,
            )), "银昼被动", value);
            attribute.set_value_to_t(AttributeType::Invisible(InvisibleAttributeType::new_reaction(
                AttributeVariableType::CriticalDamage,
                ReactionType::StellarSwirl,
            )), "银昼被动", value);
        }

        // 触发星烁反应或造成星烁反应伤害时恢复元素能量，不参与伤害计算，故不实现。
    }
}

pub struct Silverdawn;

impl WeaponTrait for Silverdawn {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::Silverdawn,
        internal_name: "Bow_Silverdawn",
        weapon_type: WeaponType::Bow,
        weapon_sub_stat: Some(WeaponSubStatFamily::CriticalDamage96),
        weapon_base: WeaponBaseATKFamily::ATK674,
        star: 5,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(crate::common::i18n::locale!(
            zh_cn: "装备者施放元素战技或元素爆发时，获得「白冕的遗礼」：攻击力提升 <span style=\"color: #409EFF;\">40%-52%-64%-76%-88%</span> ，星烁反应的暴击伤害提升 <span style=\"color: #409EFF;\">40%-52%-64%-76%-88%</span> ，持续6秒。持续期间，装备者触发星烁反应或造成星烁反应伤害时，会使该效果的持续时间延长3秒，每次效果持续期间至多触发8次，每0.1秒至多触发一次；此外，装备者触发星烁反应或造成星烁反应伤害时，还会为装备者恢复 <span style=\"color: #409EFF;\">10-10.5-11-11.5-12</span> 点元素能量，每18秒至多触发一次。装备者处于队伍后台时，依然能触发上述效果。",
            en: "The equipping character gains \"White Crown's Bequest\" for 6s after using an Elemental Skill or Elemental Burst, increasing their ATK by <span style=\"color: #409EFF;\">40%-52%-64%-76%-88%</span> and Stellar Glimmer reaction CRIT DMG by <span style=\"color: #409EFF;\">40%-52%-64%-76%-88%</span>. Its duration is extended by 3s when the equipping character triggers a Stellar Glimmer reaction or deals Stellar Glimmer reaction DMG while \"White Crown's Bequest\" is active. This extension can occur once every 0.1s, up to 8 times per instance of \"White Crown's Bequest\". Additionally, the equipping character regenerates <span style=\"color: #409EFF;\">10-10.5-11-11.5-12</span> Elemental Energy when they trigger a Stellar Glimmer reaction or deal Stellar Glimmer reaction DMG, up to once every 18s. These effects can be triggered even when the equipping character is off-field."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: crate::common::i18n::locale!(
            zh_cn: "银昼",
            en: "Silverdawn"
        )
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "rate",
            title: locale!(zh_cn: "「白冕的遗礼」覆盖率", en: "\"White Crown's Bequest\" Uptime Ratio"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 },
        },
    ]);

    fn get_effect<A: Attribute>(character: &CharacterCommonData, config: &WeaponConfig) -> Option<Box<dyn WeaponEffect<A>>> {
        let rate = match *config {
            WeaponConfig::Silverdawn { rate } => rate,
            _ => 0.0,
        };

        Some(Box::new(SilverdawnEffect {
            rate,
        }))
    }
}
