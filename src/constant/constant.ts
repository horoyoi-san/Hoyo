export const listCurrentLanguage = {
    en: { label: "English", flag: "🇬🇧" },
    vi: { label: "Tiếng Việt", flag: "🇻🇳" },
    ja: { label: "日本語", flag: "🇯🇵" },
    ko: { label: "한국어", flag: "🇰🇷" },
    zh: { label: "中文", flag: "🇨🇳" },
    de: { label: "Deutsch", flag: "🇩🇪" },
    es: { label: "Español", flag: "🇪🇸" },
    fr: { label: "Français", flag: "🇫🇷" },
    id: { label: "Bahasa Indonesia", flag: "🇮🇩" },
    pt: { label: "Português", flag: "🇵🇹" },
    ru: { label: "Русский", flag: "🇷🇺" },
    th: { label: "ไทย", flag: "🇹🇭" }
};

export const listCurrentLanguageApi : Record<string, string> = {
    ja: "jp",
    ko: "kr",
    en: "en",
    vi: "vi",
    zh: "cn",
    de: "de",
    es: "es",
    fr: "fr",
    id: "id",
    pt: "pt",
    ru: "ru",
    th: "th"
};

export const mappingStats = <Record<string, {name: string, icon: string, unit: string, baseStat: string}> > {
    "HPDelta": {
        name:"HP",
        icon:"spriteoutput/ui/avatar/icon/iconmaxhp.webp",
        unit: "",
        baseStat: "HP"
    },
    "AttackDelta": {
        name:"ATK",
        icon:"spriteoutput/ui/avatar/icon/iconattack.webp",
        unit: "",
        baseStat: "ATK"
    },
    "HPAddedRatio": {
        name:"HP",
        icon:"spriteoutput/ui/avatar/icon/iconmaxhp.webp",
        unit: "%",
        baseStat: "HP"
    },
    "AttackAddedRatio": {
        name:"ATK",
        icon:"spriteoutput/ui/avatar/icon/iconattack.webp",
        unit: "%",
        baseStat: "ATK"
    },
    "DefenceDelta": {
        name:"DEF",
        icon:"spriteoutput/ui/avatar/icon/icondefence.webp",
        unit: "",
        baseStat: "DEF"
    },
    "DefenceAddedRatio": {
        name:"DEF",
        icon:"spriteoutput/ui/avatar/icon/icondefence.webp",
        unit: "%",
        baseStat: "DEF"
    },
    "SpeedAddedRatio": {
        name:"SPD",
        icon:"spriteoutput/ui/avatar/icon/iconspeed.webp",
        unit: "%",
        baseStat: "SPD"
    },
    "BaseSpeed": {
        name:"SPD",
        icon:"spriteoutput/ui/avatar/icon/iconspeed.webp",
        unit: "",
        baseStat: "SPD"
    },
    "CriticalChanceBase": {
        name:"CRIT Rate",
        icon:"spriteoutput/ui/avatar/icon/iconcriticalchance.webp",
        unit: "%",
        baseStat: "CRITRate"
    },
    "CriticalDamageBase": {
        name:"CRIT DMG",
        icon:"spriteoutput/ui/avatar/icon/iconcriticaldamage.webp",
        unit: "%",
        baseStat: "CRITDmg"
    },
    "HealRatioBase": {
        name:"Outgoing Healing Boost",
        icon:"spriteoutput/ui/avatar/icon/iconhealratio.webp",
        unit: "%",
        baseStat: "HealBoost"
    },
    "StatusProbabilityBase": {
        name:"Effect Hit Rate",
        icon:"spriteoutput/ui/avatar/icon/iconstatusprobability.webp",
        unit: "%",
        baseStat: "EffectHitRate"
    },
    "StatusResistanceBase": {
        name:"Effect RES",
        icon:"spriteoutput/ui/avatar/icon/iconstatusresistance.webp",
        unit: "%",
        baseStat: "EffectRES"
    },
    "BreakDamageAddedRatioBase": {
        name:"Break Effect",
        icon:"spriteoutput/ui/avatar/icon/iconbreakup.webp",
        unit: "%",
        baseStat: "BreakEffect"
    },
    "SpeedDelta": {
        name:"SPD",
        icon:"spriteoutput/ui/avatar/icon/iconspeed.webp",
        unit: "",
        baseStat: "SPD"
    },
    "PhysicalAddedRatio": {
        name:"Physical DMG Boost",
        icon:"spriteoutput/ui/avatar/icon/iconphysicaladdedratio.webp",
        unit: "%",
        baseStat: "PhysicalAdd"
    },
    "FireAddedRatio": {
        name:"Fire DMG Boost",
        icon:"spriteoutput/ui/avatar/icon/iconfireaddedratio.webp",
        unit: "%",
        baseStat: "FireAdd"
    },
    "IceAddedRatio": {
        name:"Ice DMG Boost",
        icon:"spriteoutput/ui/avatar/icon/iconiceaddedratio.webp",
        unit: "%",
        baseStat: "IceAdd"
    },
    "ThunderAddedRatio": {
        name:"Thunder DMG Boost",
        icon:"spriteoutput/ui/avatar/icon/iconthunderaddedratio.webp",
        unit: "%",
        baseStat: "ThunderAdd"
    },
    "WindAddedRatio": {
        name:"Wind DMG Boost",
        icon:"spriteoutput/ui/avatar/icon/iconwindaddedratio.webp",
        unit: "%",
        baseStat: "WindAdd"
    },
    "QuantumAddedRatio": {
        name:"Quantum DMG Boost",
        icon:"spriteoutput/ui/avatar/icon/iconquantumaddedratio.webp",
        unit: "%",
        baseStat: "QuantumAdd"
    },
    "ImaginaryAddedRatio": {
        name:"Imaginary DMG Boost",
        icon:"spriteoutput/ui/avatar/icon/iconimaginaryaddedratio.webp",
        unit: "%",
        baseStat: "ImaginaryAdd"
    },
    "ElationDamageAddedRatioBase": {
        name:"Elation DMG Boost",
        icon:"spriteoutput/ui/avatar/icon/iconjoy.webp",
        unit: "%",
        baseStat: "ElationAdd"
    },
    "SPRatioBase": {
        name:"Energy Regeneration Rate",
        icon:"spriteoutput/ui/avatar/icon/iconenergyrecovery.webp",
        unit: "%",
        baseStat: "EnergyRate"
    }
}


export const ratioStats = [
    "HPAddedRatio",
    "AttackAddedRatio",
    "DefenceAddedRatio",
    "SpeedAddedRatio",
]

export const mappingRelicSlot: Record<string, string> = {
    "1": "HEAD",
    "2": "HAND",
    "3": "BODY",
    "4": "FOOT",
    "5": "NECK",
    "6": "OBJECT",
}

export const themeColors: Record<string, { bg: string; bgHover: string; text: string; border: string }> = {
  hsr: {
    bg: '#182034',
    bgHover: '#25314b',
    text: '#e6eaf4',
    border: '#46536e'
  }
}

export * from "./importerConstant";
