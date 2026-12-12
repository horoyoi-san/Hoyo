import { brotliCompressSync, brotliDecompressSync, constants } from "node:zlib";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import path from "node:path";
import process from "node:process";

const DATA_DIR = path.resolve("data");
const API_ROOT = "https://static.nanoka.cc";
const LANGUAGES = ["en", "zh", "ja", "ko"];
const DETAIL_LANGUAGES = ["zh", "ja", "ko"];
const args = new Set(process.argv.slice(2));
const dryRun = args.has("--dry-run");
const requestedVersion = process.argv.slice(2).find((arg) => arg.startsWith("--version="))?.split("=")[1] ?? "latest";

if (!new Set(["live", "latest"]).has(requestedVersion)) {
  throw new Error("Use --version=live for production data or --version=latest for the newest test build");
}

const readJson = async (file) => JSON.parse(await readFile(file, "utf8"));
const readBrotliJson = async (file) => JSON.parse(brotliDecompressSync(await readFile(file)).toString("utf8"));
const writeBrotliJson = async (file, value) => {
  await mkdir(path.dirname(file), { recursive: true });
  const data = Buffer.from(`${JSON.stringify(value)}\n`);
  await writeFile(file, brotliCompressSync(data, { params: { [constants.BROTLI_PARAM_QUALITY]: 9 } }));
};

async function fetchJson(url) {
  const response = await fetch(url, { headers: { "user-agent": "Stellaron-SRTools character data updater" } });
  if (!response.ok) throw new Error(`${response.status} ${response.statusText}: ${url}`);
  return response.json();
}

async function fetchPool(items, limit, task) {
  const results = new Array(items.length);
  let cursor = 0;
  const workers = Array.from({ length: Math.min(limit, items.length) }, async () => {
    while (cursor < items.length) {
      const index = cursor++;
      results[index] = await task(items[index], index);
    }
  });
  await Promise.all(workers);
  return results;
}

const localized = (source, previous = {}) => {
  if (typeof source === "string") return { ...previous, en: source };
  return { ...previous, ...(source && typeof source === "object" ? source : {}) };
};
const nanokaLocalized = (source, previous = {}) => ({
  ...previous,
  ...(source?.en ? { en: source.en } : {}),
  ...(source?.zh ? { cn: source.zh, cht: source.zh } : {}),
  ...(source?.ja ? { jp: source.ja } : {}),
  ...(source?.ko ? { kr: source.ko } : {}),
});
const mergeLocale = (target, translated, language) => {
  if (!target || !translated || typeof target !== "object" || typeof translated !== "object") return;
  const localeKeys = language === "zh" ? ["cn", "cht"] : language === "ja" ? ["jp"] : ["kr"];
  if (typeof translated.en === "string") {
    for (const key of localeKeys) target[key] = translated.en;
  }
  for (const [key, value] of Object.entries(translated)) {
    if (value && typeof value === "object" && target[key] && typeof target[key] === "object") {
      if (Array.isArray(value) && Array.isArray(target[key])) value.forEach((entry, index) => mergeLocale(target[key][index], entry, language));
      else if (!Array.isArray(value) && !Array.isArray(target[key])) mergeLocale(target[key], value, language);
    }
  }
};
const record = (value) => value && typeof value === "object" && !Array.isArray(value) ? value : {};
const number = (value, fallback = 0) => Number.isFinite(Number(value)) ? Number(value) : fallback;
const idPath = (id) => String(id);
const skillIconAvatarId = (iconName, pointId) => {
  const iconId = iconName.match(/^skillicon_(\d+)_/)?.[1];
  return iconId ? iconId.replace(/^1(?=8\d{3}$)/, "") : String(pointId).slice(0, -3);
};
const imagePaths = (id) => ({
  DefaultAvatarHeadIconPath: `spriteoutput/avataricon/avatar/${id}.webp`,
  AvatarSideIconPath: `spriteoutput/avatarroundicon/avatar/${id}.webp`,
  AvatarMiniIconPath: `spriteoutput/avatarminiicon/${id}.webp`,
  AvatarGachaResultImgPath: `spriteoutput/avatardrawcardresult/${id}.webp`,
  ActionAvatarHeadIconPath: `spriteoutput/avatariconteam/${id}b.webp`,
  SideAvatarHeadIconPath: `spriteoutput/avatariconteam/${id}.webp`,
  WaitingAvatarHeadIconPath: `spriteoutput/avatariconteam/${id}.webp`,
  AvatarCutinImgPath: `spriteoutput/avatarcutinfigures/${id}.webp`,
  AvatarCutinBgImgPath: `spriteoutput/avatarcutinbg/${id}.webp`,
  AvatarCutinFrontImgPath: `spriteoutput/avatardrawcard/${id}.webp`,
  AvatarIconPath: `spriteoutput/avatarshopicon/avatar/${id}.webp`,
});

function convertStats(stats) {
  return Object.fromEntries(Object.entries(record(stats)).map(([promotion, value]) => {
    const stat = record(value);
    return [promotion, {
      Promotion: number(promotion),
      MaxLevel: number(stat.max_level),
      WorldLevelRequirement: 0,
      PlayerLevelRequirement: 0,
      AttackBase: number(stat.attack_base),
      AttackAdd: number(stat.attack_add),
      DefenceBase: number(stat.defence_base),
      DefenceAdd: number(stat.defence_add),
      HPBase: number(stat.hp_base),
      HPAdd: number(stat.hp_add),
      SpeedBase: number(stat.speed_base),
      CriticalChance: number(stat.critical_chance),
      CriticalDamage: number(stat.critical_damage),
      BaseAggro: number(stat.base_aggro),
      Cost: (stat.cost ?? []).map((item) => ({ ItemID: number(item.item_id), ItemNum: number(item.item_num) })),
    }];
  }));
}

function convertRelics(value, previous = {}) {
  const relics = record(value);
  return {
    ...previous,
    Set4IDList: relics.set4_id_list ?? previous.Set4IDList ?? [],
    Set2IDList: relics.set2_id_list ?? previous.Set2IDList ?? [],
    PropertyList3: relics.property_list3 ?? previous.PropertyList3 ?? [],
    PropertyList4: relics.property_list4 ?? previous.PropertyList4 ?? [],
    PropertyList5: relics.property_list5 ?? previous.PropertyList5 ?? [],
    PropertyList6: relics.property_list6 ?? previous.PropertyList6 ?? [],
    PropertyList: (relics.property_list ?? previous.PropertyList ?? []).map((item) => ({
      RelicType: item.relic_type ?? item.RelicType,
      PropertyType: item.property_type ?? item.PropertyType,
    })),
    SubAffixPropertyList: relics.sub_affix_property_list ?? previous.SubAffixPropertyList ?? [],
    ScoreRankList: relics.score_rank_list ?? previous.ScoreRankList ?? [],
    LocalCriticalChance: previous.LocalCriticalChance ?? { Value: 0 },
  };
}

function convertExtra(extra, previous = {}) {
  const old = record(previous);
  return Object.fromEntries(Object.entries(record(extra)).map(([key, raw]) => {
    const item = record(raw);
    const before = record(old[key]);
    return [key, {
      ID: number(item.id, number(before.ID, Number(key))),
      Desc: nanokaLocalized(item.desc, before.Desc),
      Name: nanokaLocalized(item.name, before.Name),
      Icon: item.icon ? `spriteoutput/bufficon/inlevel/${item.icon}` : before.Icon ?? "",
      Param: item.param_list ?? before.Param ?? [],
      EffectType: number(item.effect_type, number(before.EffectType)),
    }];
  }));
}

function convertRanks(ranks, previous = {}) {
  const old = record(previous);
  return Object.fromEntries(Object.entries(record(ranks)).map(([key, raw]) => {
    const rank = record(raw);
    const before = record(old[key]);
    const rankNo = number(key);
    const iconName = String(rank.icon ?? "").toLowerCase().replace(/\.png$/, ".webp");
    return [String(rank.id ?? key), {
      Rank: rankNo,
      ID: number(rank.id, number(before.ID, Number(key))),
      Name: localized(rank.name, before.Name),
      Desc: localized(rank.desc, before.Desc),
      RankAbility: before.RankAbility ?? [],
      SkillAddLevelList: before.SkillAddLevelList ?? {},
      Icon: iconName ? `spriteoutput/skillicons/avatar/${rank.id ? String(rank.id).slice(0, -2) : ""}/${iconName}` : before.Icon ?? "",
      Image: before.Image ?? "",
      Param: rank.param_list ?? before.Param ?? [],
      Extra: convertExtra(rank.extra, before.Extra),
    }];
  }));
}

function convertSkills(skills, previous = {}) {
  const old = record(previous);
  const entries = Object.entries(record(skills));
  const abilityTypes = {
    Normal: "Normal",
    BPSkill: "BPSkill",
    Ultra: "Ultra",
    Maze: "Maze",
    MazeNormal: "MazeNormal",
    Talent: "Unknown",
  };
  return Object.fromEntries(entries.map(([key, raw]) => {
    const skill = record(raw);
    const type = String(skill.type ?? "");
    const before = record(old[key]);
    return [String(skill.id ?? key), {
      ID: number(skill.id, number(before.ID, Number(key))),
      Name: localized(skill.name, before.Name),
      Tag: localized(skill.tag, before.Tag),
      TypeDesc: localized(skill.type_name, before.TypeDesc),
      MaxLevel: number(skill.max_level, Object.keys(record(skill.level)).length),
      Level: Object.fromEntries(Object.entries(record(skill.level)).map(([level, value]) => [level, {
        Level: number(value.level, Number(level)),
        Param: value.param_list ?? [],
      }])),
      Icon: before.Icon ?? `spriteoutput/skillicons/avatar/${String(skill.id ?? key).slice(0, -2)}/skillicon_${String(skill.id ?? key).slice(0, -2)}_${type.toLowerCase()}.webp`,
      Desc: localized(skill.desc, before.Desc),
      SimpleDesc: localized(skill.simple_desc, before.SimpleDesc),
      RatedSkillTreeID: before.RatedSkillTreeID ?? [],
      RatedRankID: before.RatedRankID ?? [],
      Extra: convertExtra(skill.extra, before.Extra),
      SimpleExtra: convertExtra(skill.simple_extra, before.SimpleExtra),
      SPBase: skill.sp_base ?? null,
      StanceDamageDisplay: (skill.show_stance_list ?? []).reduce((sum, amount) => sum + number(amount), 0),
      SPMultipleRatio: skill.sp_multiple_ratio ?? null,
      BPNeed: skill.bp_need ?? null,
      BPAdd: skill.bp_add ?? null,
      StanceDamageType: skill.stance_damage_type ?? null,
      AttackType: abilityTypes[type] ?? "Unknown",
      SkillEffect: skill.skill_effect ?? "",
    }];
  }));
}

function convertSkillTrees(trees, previous = {}) {
  const old = record(previous);
  return Object.fromEntries(Object.entries(record(trees)).map(([anchor, rawGroup]) => {
    const group = record(rawGroup);
    const normalizedAnchor = anchor.charAt(0).toUpperCase() + anchor.slice(1);
    return [normalizedAnchor, Object.fromEntries(Object.entries(group).map(([level, raw]) => {
      const point = record(raw);
      const before = record(record(old[normalizedAnchor] ?? old[anchor])[level]);
      const iconName = point.icon ? String(point.icon).toLowerCase().replace(/\.png$/, ".webp") : "";
      const iconPath = iconName
        ? (/^skillicon_/.test(iconName)
          ? `spriteoutput/skillicons/avatar/${skillIconAvatarId(iconName, point.point_id)}/${iconName}`
          : `spriteoutput/ui/avatar/icon/${iconName}`)
        : before.Icon ?? "";
      return [level, {
        PointID: number(point.point_id, number(before.PointID)),
        PointType: number(point.point_type, number(before.PointType)),
        AnchorType: point.anchor ?? normalizedAnchor,
        Level: number(level),
        MaxLevel: number(point.max_level, number(before.MaxLevel)),
        PrePoint: point.pre_point ?? [],
        StatusAddList: (point.status_add_list ?? []).map((item) => ({
          PropertyType: item.property_type,
          Value: number(item.value),
        })),
        LevelUpSkillID: point.level_up_skill_id ?? [],
        Icon: iconPath,
        PointName: localized(point.point_name, before.PointName),
        PointDesc: localized(point.point_desc, before.PointDesc),
        Extra: convertExtra(point.extra, before.Extra),
        Param: point.param_list ?? [],
      }];
    }))];
  }));
}

function convertEnhanced(value, previous = {}) {
  const old = record(previous);
  return Object.fromEntries(Object.entries(record(value)).map(([key, raw]) => {
    const form = record(raw);
    const before = record(old[key]);
    const trees = convertSkillTrees(form.skill_trees, before.SkillTrees);
    const skills = convertSkills(form.skills, before.Skills);
    linkSkillsToTraceTrees(skills, trees);
    return [key, {
      EnhancedID: number(form.enhanced_id, Number(key)),
      SPNeed: form.sp_need ?? before.SPNeed ?? null,
      Ranks: convertRanks(form.ranks, before.Ranks),
      ExRanks: convertRanks(form.ex_ranks, before.ExRanks),
      Skills: skills,
      SkillTrees: trees,
    }];
  }));
}

function linkSkillsToTraceTrees(skills, trees) {
  for (const skill of Object.values(skills)) {
    skill.RatedSkillTreeID = Object.values(trees).flatMap((levels) => {
      const point = Object.values(levels)[0];
      return point?.LevelUpSkillID.includes(skill.ID) ? [point.PointID] : [];
    });
  }
}

function toIndexEntry(id, listing, detail, previous) {
  const old = record(previous);
  const localizedNames = {
    ...record(old.Name),
    ...(listing.en ? { en: listing.en } : {}),
    ...(listing.zh ? { cn: listing.zh, cht: listing.zh } : {}),
    ...(listing.ja ? { jp: listing.ja } : {}),
    ...(listing.ko ? { kr: listing.ko } : {}),
  };
  const name = localized(detail.name, localizedNames);
  return {
    ...old,
    ID: number(id),
    BaseType: detail.base_type ?? listing.baseType ?? old.BaseType,
    DamageType: detail.damage_type ?? listing.damageType ?? old.DamageType,
    Name: name,
    Image: old.Image ?? imagePaths(id),
    Release: old.Release ?? true,
    MaxPromotion: 6,
    MaxRank: 6,
    SPNeed: detail.sp_need ?? old.SPNeed ?? null,
    Rarity: detail.rarity ?? listing.rank ?? old.Rarity,
    BGDesc: localized(detail.desc, old.BGDesc),
    Lightcones: detail.lightcones ?? old.Lightcones ?? [],
    Stats: convertStats(detail.stats),
    Ranks: {},
    Skills: {},
    SkillTrees: convertSkillTrees(detail.skill_trees, old.SkillTrees),
    Relics: convertRelics(detail.relics, old.Relics),
    Enhanced: null,
    Unique: old.Unique ?? null,
    MazeBuff: old.MazeBuff ?? [],
    Skins: old.Skins ?? {},
    Teams: old.Teams ?? { TeamID: 0, Position: 0, MemberList: [], BackupList1: [], BackupList2: [], BackupList3: [], BackupGroupList1: [], BackupGroupList2: [], BackupGroupList3: [] },
    Memosprite: old.Memosprite ?? null,
  };
}

function toHeavyDetail(detail, previous) {
  const old = record(previous);
  const trees = convertSkillTrees(detail.skill_trees, old.SkillTrees);
  const skills = convertSkills(detail.skills, old.Skills);
  linkSkillsToTraceTrees(skills, trees);
  return {
    Skills: skills,
    SkillTrees: trees,
    Ranks: convertRanks(detail.ranks, old.Ranks),
    ExRanks: convertRanks(detail.ex_ranks, old.ExRanks),
    Enhanced: convertEnhanced(detail.enhanced, old.Enhanced),
    Memosprite: old.Memosprite ?? null,
  };
}

const manifest = await fetchJson(`${API_ROOT}/manifest.json`);
const version = manifest?.hsr?.[requestedVersion];
if (!version) throw new Error(`Nanoka manifest has no HSR ${requestedVersion} version`);
console.log(`Loading Nanoka HSR ${requestedVersion} data (${version})…`);

const indexUrl = `${API_ROOT}/hsr/${version}/character.json`;
const nanokaIndex = await fetchJson(indexUrl);
const currentIndex = await readBrotliJson(path.join(DATA_DIR, "avatar_index.json.br"));
const detailResults = await fetchPool(Object.entries(nanokaIndex), 8, async ([id, listing]) => {
    const detailUrl = `${API_ROOT}/hsr/${version}/en/character/${id}.json`;
    try {
      const detail = await fetchJson(detailUrl);
      const translations = Object.fromEntries(await Promise.all(DETAIL_LANGUAGES.map(async (language) => {
        try { return [language, await fetchJson(`${API_ROOT}/hsr/${version}/${language}/character/${id}.json`)]; }
        catch { return [language, null]; }
      })));
      return { id, listing, detail, translations };
    } catch (error) {
      if (currentIndex[id]) return { id, listing, detail: null, error };
      throw error;
    }
  });

const nextIndex = { ...currentIndex };
const detailsToWrite = [];
const skipped = [];
for (const result of detailResults) {
  const { id, listing, detail, translations } = result;
  if (!detail) {
    skipped.push(`${id} (no detail; kept existing copy)`);
    continue;
  }
  const previousIndex = currentIndex[id];
  const previousHeavy = await readBrotliJson(path.join(DATA_DIR, "avatar_detail", `${id}.json.br`)).catch(() => ({}));
  const indexEntry = toIndexEntry(id, listing, detail, previousIndex);
  const heavy = toHeavyDetail(detail, previousHeavy);
  for (const [language, translated] of Object.entries(translations ?? {})) {
    if (translated) mergeLocale(heavy, toHeavyDetail(translated, previousHeavy), language);
  }
  nextIndex[id] = indexEntry;
  detailsToWrite.push({ id, heavy });
}

if (detailsToWrite.length === 0) throw new Error("Nanoka returned no usable character details; local data was not changed");

if (dryRun) {
  console.log(`Dry run: would update ${detailsToWrite.length} character details and add ${Object.keys(nextIndex).length - Object.keys(currentIndex).length} characters.`);
} else {
  await writeBrotliJson(path.join(DATA_DIR, "avatar_index.json.br"), nextIndex);
  await fetchPool(detailsToWrite, 8, async ({ id, heavy }) => {
    await writeBrotliJson(path.join(DATA_DIR, "avatar_detail", `${id}.json.br`), heavy);
  });
  console.log(`Updated ${detailsToWrite.length} character records from Nanoka HSR ${version}.`);
}

if (skipped.length) console.warn(`Kept existing data for: ${skipped.join(", ")}`);
