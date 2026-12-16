use crate::weapon::weapons::prelude::*;

pub struct BlazingLionfangEffect;

impl<A: Attribute> WeaponEffect<A> for BlazingLionfangEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        let refine = data.refine as f64;

        // 「焕生星火」：装备者处于队伍后台至少5秒后获得（资料参数 params[0] = 5.0），
        // 装备者不在队伍后台超过10秒后移除（params[4] = 10.0）。
        // 配装优化面向装备者自身上场输出的时段，该条件在输出窗口内视为满足且数值不随过程变化，
        // 故直接按精炼等级常驻施加攻击力提升（params[1] = 0.20 + 0.05 * (refine - 1)）。
        attribute.add_atk_percentage("炎烈狮牙被动", 0.15 + 0.05 * refine);

        // 切换上场时对附近敌人造成相当于装备者攻击力 280%-560% 的范围伤害（params[2]，每14秒至多一次），
        // 属于切换上场触发的独立伤害实例，武器效果只提供属性修改，不参与现有伤害计算，故不实现。
    }
}

pub struct BlazingLionfang;

impl WeaponTrait for BlazingLionfang {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::BlazingLionfang,
        internal_name: "Claymore_NatlanEventVennessa",
        weapon_type: WeaponType::Claymore,
        weapon_sub_stat: Some(WeaponSubStatFamily::Recharge100),
        weapon_base: WeaponBaseATKFamily::ATK510,
        star: 4,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(locale!(
            zh_cn: "装备者处于队伍后台至少5秒后，获得「焕生星火」效果：攻击力提升 <span style=\"color: #409EFF;\">20%-25%-30%-35%-40%</span> 。在战斗状态下，切换上场时会对附近的敌人造成相当于装备者攻击力 <span style=\"color: #409EFF;\">280%-350%-420%-490%-560%</span> 的范围伤害，该效果每14秒至多触发一次。不处于队伍后台超过10秒后，「焕生星火」效果将会移除。",
            en: "After the equipping character has been off-field for at least 5s, they gain the Revitalizing Spark effect: ATK is increased by <span style=\"color: #409EFF;\">20%-25%-30%-35%-40%</span> . Switching them on-field while in combat will deal AoE DMG to nearby opponents equal to <span style=\"color: #409EFF;\">280%-350%-420%-490%-560%</span> of the equipping character's ATK, and this can be triggered once every 14s. The Revitalizing Spark effect will be canceled after the character has been on-field for more than 10s."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: locale!(
            zh_cn: "炎烈狮牙",
            en: "Blazing Lionfang"
        )
    };

    fn get_effect<A: Attribute>(_character: &CharacterCommonData, _config: &WeaponConfig) -> Option<Box<dyn WeaponEffect<A>>> {
        Some(Box::new(BlazingLionfangEffect))
    }
}
