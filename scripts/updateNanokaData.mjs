import { brotliCompressSync, brotliDecompressSync, constants } from "node:zlib";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import path from "node:path";
import process from "node:process";

// Download and convert one Nanoka category per invocation. Preserve the app's
// existing localized strings and game-specific fields wherever Nanoka omits them.
const category = process.argv[2]?.toLowerCase();
const sources = {
  avatar: { index: "character.json", details: (id) => `en/character/${id}.json` },
  lightcone: { index: "lightcone.json", details: (id) => `en/lightcone/${id}.json` },
  relic: { index: "relicset.json", details: (id) => `en/relicset/${id}.json` },
  monster: { index: "monster.json", details: (id) => `en/monster/${id}.json` },
  moc: { index: "maze.json", versionMap: "en/maze/version.json", details: (id) => `en/maze/${id}.json`, target: "moc.json.br" },
  pf: { index: "maze_extra.json", details: (id) => `en/story/${id}.json`, target: "pf.json.br" },
  as: { index: "maze_boss.json", details: (id) => `en/boss/${id}.json`, target: "as.json.br" },
  aa: { index: "maze_peak.json", versionMap: "en/peak/version.json", details: (id) => `en/peak/${id}.json`, target: "peak.json.br" },
};
if (!sources[category]) throw new Error(`Choose one category: ${Object.keys(sources).join(", ")}`);
const dryRun = process.argv.includes("--dry-run");
const requestedVersion = process.argv.find((arg) => arg.startsWith("--version="))?.split("=")[1] ?? "latest";
if (!new Set(["live", "latest"]).has(requestedVersion)) throw new Error("Use --version=live or --version=latest");

const api = "https://static.nanoka.cc";
const root = path.resolve("data");
const nanokaLocales = ["zh", "ja", "ko"];
const cacheVersion = process.argv.find((arg) => arg.startsWith("--apply-cache="))?.split("=")[1];
async function getJson(url) {
  const response = await fetch(url, { headers: { "user-agent": "Stellaron-SRTools data updater" } });
  if (!response.ok) throw new Error(`${response.status} ${response.statusText}: ${url}`);
  return response.json();
}

const source = sources[category];
const cachedVersions = await (async () => {
  try { return await (await import("node:fs/promises")).readdir(path.join(root, "nanoka", category)); }
  catch { return []; }
})();
const cachedLatest = cachedVersions.filter((name) => /^\d+(\.\d+)+$/.test(name)).sort((a, b) => b.localeCompare(a, undefined, { numeric: true }))[0];
const version = cacheVersion ?? (requestedVersion === "latest" ? cachedLatest : cachedVersions.includes(requestedVersion) ? requestedVersion : null);
let listing;
let details;
if (version) {
  const base = path.join(root, "nanoka", category, version);
  listing = JSON.parse(await readFile(path.join(base, "index.json"), "utf8"));
  const ids = await readFile(path.join(base, "ids.json"), "utf8").then(JSON.parse).catch(() => Object.keys(listing));
  details = await Promise.all(ids.map(async (id) => {
    const detail = JSON.parse(await readFile(path.join(base, `${id}.json`), "utf8"));
    const localized = Object.fromEntries(await Promise.all(nanokaLocales.map(async (lang) => {
      const cached = await readFile(path.join(base, `${id}.${lang}.json`), "utf8").then(JSON.parse).catch(() => null);
      if (cached) return [lang, cached];
      try { return [lang, await getJson(`${api}/hsr/${version}/${source.details(id).replace(/^en\//, `${lang}/`)}`)]; }
      catch { return [lang, null]; }
    })));
    return [id, listing[id], detail, localized];
  }));
} else {
  const manifest = await getJson(`${api}/manifest.json`);
  const sourceVersion = manifest?.hsr?.[requestedVersion];
  if (!sourceVersion) throw new Error(`No HSR ${requestedVersion} version in Nanoka manifest`);
  listing = await getJson(`${api}/hsr/${sourceVersion}/${source.index}`);
  let entries = Object.entries(listing ?? {});
  if (source.versionMap) {
    const versionMap = await getJson(`${api}/hsr/${sourceVersion}/${source.versionMap}`);
    const versionKey = sourceVersion.match(/^\d+\.\d+/)?.[0];
    const selected = versionMap?.[versionKey] ?? versionMap?.static ?? Object.values(versionMap ?? {}).findLast((value) => Array.isArray(value) && value.length);
    const ids = (Array.isArray(selected) ? selected : [selected]).filter((id) => id != null).map(String);
    if (!ids.length) throw new Error(`Nanoka ${category} version map has no active IDs for ${versionKey}`);
    entries = ids.map((id) => [id, listing[id] ?? { id }]);
  }
if (!entries.length) throw new Error(`Nanoka returned an empty ${category} index; local data was not changed`);
  details = new Array(entries.length);
  let cursor = 0;
  await Promise.all(Array.from({ length: Math.min(8, entries.length) }, async () => {
    while (cursor < entries.length) {
      const index = cursor++;
      const [id, item] = entries[index];
      const detail = await getJson(`${api}/hsr/${sourceVersion}/${source.details(id)}`);
      const localized = Object.fromEntries(await Promise.all(nanokaLocales.map(async (lang) => {
        try { return [lang, await getJson(`${api}/hsr/${sourceVersion}/${source.details(id).replace(/^en\//, `${lang}/`)}`)]; }
        catch { return [lang, null]; }
      })));
      details[index] = [id, item, detail, localized];
    }
  }));
  if (!dryRun) {
    const outDir = path.join(root, "nanoka", category, sourceVersion);
    await mkdir(outDir, { recursive: true });
    await writeFile(path.join(outDir, "index.json"), `${JSON.stringify(listing, null, 2)}\n`);
    await writeFile(path.join(outDir, "ids.json"), `${JSON.stringify(details.map(([id]) => id), null, 2)}\n`);
    await Promise.all(details.flatMap(([id, , detail, localized]) => [
      writeFile(path.join(outDir, `${id}.json`), `${JSON.stringify(detail, null, 2)}\n`),
      ...Object.entries(localized).filter(([, value]) => value).map(([lang, value]) => writeFile(path.join(outDir, `${id}.${lang}.json`), `${JSON.stringify(value, null, 2)}\n`)),
    ]));
  }
  // The category converter below writes the app dataset after the whole feed
  // has downloaded and validated successfully.
  globalThis.nanokaSourceVersion = sourceVersion;
}
if (!details.some(([, , value]) => value && typeof value === "object")) throw new Error(`Nanoka returned no usable ${category} details`);
const localize = (value, before = {}) => {
  if (typeof value === "string") return { ...before, en: value };
  if (!value || typeof value !== "object") return before;
  return { ...before, ...(value.en ? { en: value.en } : {}), ...(value.zh ? { cn: value.zh, cht: value.zh } : {}), ...(value.ja ? { jp: value.ja } : {}), ...(value.ko ? { kr: value.ko } : {}) };
};
const addTranslation = (target, value, lang) => {
  if (typeof value !== "string" || !value || !target || typeof target !== "object") return;
  const keys = lang === "zh" ? ["cn", "cht"] : lang === "ja" ? ["jp"] : ["kr"];
  for (const key of keys) target[key] = value;
};
const old = JSON.parse(brotliDecompressSync(await readFile(path.join(root, source.target ?? `${category}.json.br`))).toString("utf8"));
const lookup = (value) => value && typeof value === "object" ? value : {};
const buff = (raw, fallback = {}, id = 0) => ({
  ...fallback,
  ID: Number(raw?.id ?? id ?? fallback.ID ?? 0),
  Param: raw?.param_list ?? raw?.param ?? raw?.ParamList ?? fallback.Param ?? [],
  Icon: raw?.icon ?? fallback.Icon ?? "",
  Name: localize(raw?.name, fallback.Name),
  Desc: localize(raw?.desc ?? raw?.description, fallback.Desc),
});
const targetList = (list, previous = []) => (list ?? []).map((raw, index) => {
  const prior = previous[index] ?? {};
  const value = Array.isArray(raw.param) ? raw.param : raw.param == null ? [] : [raw.param];
  return { ID: Number(raw.id ?? prior.ID ?? index + 1), Name: localize(raw.name, prior.Name), Param: value };
});
let monsterMap = {};
if (["moc", "pf", "as", "aa"].includes(category)) {
  try { monsterMap = JSON.parse(brotliDecompressSync(await readFile(path.join(root, "monster.json.br"))).toString("utf8")); }
  catch { /* use source ids as event labels if the monster dataset is unavailable */ }
}
const eventList = (list = [], infiniteList = {}) => (list ?? []).map((raw) => {
  const waves = (raw.monster_list ?? []).map((wave) => Array.isArray(wave)
    ? wave.map(Number).filter(Boolean)
    : Object.entries(wave ?? {}).sort(([a], [b]) => a.localeCompare(b, undefined, { numeric: true })).map(([, id]) => Number(id)).filter(Boolean));
  const firstMonster = waves.flat()[0];
  const monsterName = monsterMap[String(firstMonster)]?.Name;
  const name = typeof raw.name === "string" ? { en: raw.name } : { ...(monsterName ?? {}), ...(raw.stage_name && typeof raw.stage_name === "string" ? { en: raw.stage_name } : {}) };
  const infinite = Object.values(infiniteList ?? {}).filter((wave) => String(wave.infinite_wave_id ?? wave.id ?? "").startsWith(String(raw.stage_id))).map((wave) => ({
    ID: Number(wave.infinite_wave_id ?? wave.id ?? 0),
    MaxMonsterCount: Number(wave.max_monster_count ?? 0),
    MonsterList: wave.monster_group_id_list ?? wave.monster_list ?? [],
    EliteGroup: Number(wave.elite_group ?? 0),
  }));
  return {
    ID: Number(raw.stage_id ?? raw.id ?? 0),
    Name: name,
    HardLevelGroup: Number(raw.hard_level_group ?? 0),
    EliteGroup: Number(raw.elite_group ?? 0),
    Level: Number(raw.level ?? 0),
    Release: raw.release !== false,
    MonsterList: waves,
    Invasion: null,
    Infinite: infinite.length ? infinite : null,
  };
});
const mazeBuffs = (raw, previous = []) => (raw ?? []).map((item, index) => buff(item, previous[index], index + 1));
const defaultDate = (value) => String(value ?? "");

if (["moc", "pf", "as", "aa"].includes(category)) {
  const next = { ...old };
  if (category === "moc") {
    for (const [id, indexItem, detail, translations] of details) {
      if (!Array.isArray(detail) || !detail.length) continue;
      const previous = old[id] ?? {};
      const rows = detail.filter((row) => row?.id && row?.name && (row.event_id_list1?.length || row.event_id_list2?.length));
      if (!rows.length) continue;
      const first = rows[0];
      const levels = rows.map((row, order) => {
        const prior = previous.Level?.[order] ?? {};
        const challenge = (row.challenge ?? []).map((target, index) => ({ name: target.name, param: target.param }));
        const turbulence = row.desc ? [buff({ id: row.id, name: row.group_name, desc: row.desc, param: row.param }, prior.MazeBuff?.[0], row.id)] : [];
        return {
          Floor: order + 1, ID: Number(row.id), StageNum: order + 1,
          Name: localize(row.name ?? row.group_name, prior.Name),
          Target: targetList(challenge, prior.Target), TurnLimit: Number(row.countdown ?? 0),
          DamageType1: row.damage_type1 ?? [], DamageType2: row.damage_type2 ?? [],
          MazeBuff: turbulence,
          EventList1: eventList(row.event_id_list1), EventList2: eventList(row.event_id_list2),
        };
      });
      next[id] = {
        ...previous, ID: Number(id), ChallengeGroupType: "Memory",
        Name: { ...(previous.Name ?? {}), en: "Memory of Chaos" },
        BeginTime: defaultDate(first.begin_time), EndTime: defaultDate(rows.at(-1).end_time),
        Level: levels, Tierce: previous.Tierce ?? null,
      };
      for (const [lang, translatedDetail] of Object.entries(translations ?? {})) {
        if (!translatedDetail || !Array.isArray(translatedDetail)) continue;
        const translatedRows = translatedDetail.filter((row) => row?.id && row?.name && (row.event_id_list1?.length || row.event_id_list2?.length));
        translatedRows.forEach((row, order) => {
          const level = next[id].Level?.[order];
          addTranslation(level?.Name, row.name ?? row.group_name, lang);
          (row.challenge ?? []).forEach((target, index) => addTranslation(level?.Target?.[index]?.Name, target.name, lang));
          if (level?.MazeBuff?.[0]) {
            addTranslation(level.MazeBuff[0].Name, row.group_name, lang);
            addTranslation(level.MazeBuff[0].Desc, row.desc, lang);
          }
        });
      }
    }
  }
  if (category === "pf") {
    for (const [id, item, detail, translations] of details) {
      const previous = old[id] ?? {};
      const makeLevel = (row, order) => {
        const prior = previous.Level?.[order] ?? {};
        const targets = targetList(row.challenge ?? [], prior.Target);
        return {
          Floor: order + 1, ID: Number(row.id), StageNum: order + 1,
          Name: localize(row.name, prior.Name), Target: targets,
          DamageType1: row.damage_type1 ?? [], DamageType2: row.damage_type2 ?? [],
          MazeBuff: mazeBuffs(row.buff_list, prior.MazeBuff),
          EventList1: eventList(row.event_id_list1, row.infinite_list), EventList2: eventList(row.event_id_list2, row.infinite_list),
          TurnLimit: Number(row.countdown ?? 0),
          BattleTarget: (row.challenge ?? []).map((target, index) => ({ ID: Number(target.id ?? index + 1), Param: Array.isArray(target.param) ? target.param : target.param == null ? [] : [target.param], Name: localize(target.name) })),
          ClearScore: Number(row.clear_score ?? 0),
        };
      };
      const options = mazeBuffs(detail.option, previous.Option);
      const subOptions = mazeBuffs(detail.sub_option, previous.SubOption);
      const groupName = localize(detail.name ?? item, localize(item, previous.Name));
      next[id] = {
        ...previous, ID: Number(id), ChallengeGroupType: "Story", Name: groupName,
        BeginTime: defaultDate(detail.begin_time ?? item.begin), EndTime: defaultDate(detail.end_time ?? item.end),
        Option: options, SubOption: subOptions, Level: (detail.level ?? []).map(makeLevel), Tierce: previous.Tierce ?? null,
      };
      for (const [lang, td] of Object.entries(translations ?? {})) {
        if (!td) continue;
        addTranslation(next[id].Name, td.name, lang);
        for (const key of ["Option", "SubOption"]) {
          const sourceList = key === "Option" ? td.option : td.sub_option;
          (sourceList ?? []).forEach((raw, index) => {
            addTranslation(next[id][key]?.[index]?.Name, raw.name, lang);
            addTranslation(next[id][key]?.[index]?.Desc, raw.desc ?? raw.description, lang);
          });
        }
        (td.level ?? []).forEach((row, order) => {
          const level = next[id].Level?.[order];
          addTranslation(level?.Name, row.name, lang);
          (row.challenge ?? []).forEach((target, index) => addTranslation(level?.Target?.[index]?.Name, target.name, lang));
          for (const [field, sourceList] of [["MazeBuff", row.buff_list]]) sourceList?.forEach((raw, index) => {
            addTranslation(level?.[field]?.[index]?.Name, raw.name, lang);
            addTranslation(level?.[field]?.[index]?.Desc, raw.desc ?? raw.description, lang);
          });
        });
      }
    }
  }
  if (category === "as") {
    const asMonster = (raw, id) => {
      if (!raw) return null;
      const tags = raw.tag_list ?? [];
      const phases = raw.phase_list ?? [];
      return {
        ID: Number(id),
        Tag: tags.map((tag, index) => ({ ID: Number(tag.skill_id ?? index + 1), Name: localize(tag.name), BriefDescription: localize(tag.desc), Param: tag.param ?? [], SkillID: tag.skill_id ?? null, Effect: [] })),
        Phase: phases.map((phase, index) => ({ ID: Number(phase.id ?? index + 1), Name: localize(phase.name), Answer: localize(phase.answer), Description: localize(phase.desc ?? phase.description), SkillList: (phase.skill_list ?? []).map((skill, skillIndex) => ({ ID: Number(skill.id ?? skillIndex + 1), SkillType: skill.skill_type ?? "", Name: localize(skill.name), TextList: (skill.text_list ?? []).map((text, textIndex) => ({ ID: Number(text.id ?? textIndex + 1), Description: localize(text.desc ?? text.description), Param: text.param ?? [], Effect: [] })) })) })),
        DifficultyGuide: (raw.difficulty_guide_list ?? []).map((guide, index) => ({ ID: Number(guide.id ?? index + 1), Description: localize(guide.desc ?? guide.description), Param: guide.param ?? [], SkillID: guide.skill_id ?? null })),
        TextGuide: (raw.text_guide_list ?? []).map((guide, index) => ({ ID: Number(guide.id ?? index + 1), Description: localize(guide.desc ?? guide.description), Param: guide.param ?? [] })),
      };
    };
    for (const [id, item, detail, translations] of details) {
      const previous = old[id] ?? {};
      const buffs = [1, 2, 3].map((side) => mazeBuffs(detail[`buff_list${side}`], previous[`BuffList${side}`] ?? []));
      const levels = (detail.level ?? []).map((row, order) => {
        const prior = previous.Level?.[order] ?? {};
        return {
          Floor: order + 1, ID: Number(row.id), StageNum: order + 1,
          Name: localize(row.name, prior.Name), Target: targetList(row.challenge ?? [], prior.Target),
          DamageType1: row.damage_type1 ?? [], DamageType2: row.damage_type2 ?? [],
          MazeBuff: mazeBuffs(row.buff_list, prior.MazeBuff), TurnLimit: Number(row.countdown ?? 0),
          EventList1: eventList(row.event_id_list1, row.infinite_list), EventList2: eventList(row.event_id_list2, row.infinite_list),
          Monster1: asMonster(row.boss_monster_config1, row.boss_monster_id1),
          Monster2: asMonster(row.boss_monster_config2, row.boss_monster_id2), Monster3: null,
        };
      });
      next[id] = { ...previous, ID: Number(id), ChallengeGroupType: "Boss", Name: localize(detail.name ?? item, localize(item, previous.Name)), BeginTime: defaultDate(detail.begin_time ?? item.begin), EndTime: defaultDate(detail.end_time ?? item.end), BuffList1: buffs[0], BuffList2: buffs[1], BuffList3: buffs[2].length ? buffs[2] : null, Level: levels, Tierce: previous.Tierce ?? null };
      for (const [lang, td] of Object.entries(translations ?? {})) {
        if (!td) continue;
        addTranslation(next[id].Name, td.name, lang);
        for (const side of [1, 2, 3]) (td[`buff_list${side}`] ?? []).forEach((raw, index) => {
          addTranslation(next[id][`BuffList${side}`]?.[index]?.Name, raw.name, lang);
          addTranslation(next[id][`BuffList${side}`]?.[index]?.Desc, raw.desc ?? raw.description, lang);
        });
        (td.level ?? []).forEach((row, order) => {
          const level = next[id].Level?.[order];
          addTranslation(level?.Name, row.name, lang);
          (row.challenge ?? []).forEach((target, index) => addTranslation(level?.Target?.[index]?.Name, target.name, lang));
          for (const [field, sourceList] of [["MazeBuff", row.buff_list]]) sourceList?.forEach((raw, index) => {
            addTranslation(level?.[field]?.[index]?.Name, raw.name, lang);
            addTranslation(level?.[field]?.[index]?.Desc, raw.desc ?? raw.description, lang);
          });
        });
      }
    }
  }
  if (category === "aa") {
    const toConfig = (row, previous = {}) => ({
      ...previous, ID: Number(row?.id ?? previous.ID ?? 0), Name: localize(row?.hard_name ?? row?.name, previous.Name),
      BattleTarget: targetList(row?.challenge ?? [], previous.BattleTarget), DamageType: row?.damage_type ?? [],
      MazeBuff: mazeBuffs(row?.tag_list ?? row?.buff_list, previous.MazeBuff), TurnLimit: Number(row?.countdown ?? 0),
      EventList: eventList(row?.event_id_list, row?.infinite_list),
    });
    for (const [id, item, detail, translations] of details) {
      const previous = old[id] ?? {};
      const name = localize(detail.name ?? item, localize(item, previous.Name));
      const pre = (detail.pre_level ?? []).map((row, index) => toConfig(row, previous.PreLevel?.[index]));
      const bossLevel = detail.boss_level ? toConfig(detail.boss_level, previous.BossLevel) : null;
      const bossConfigRaw = detail.boss_config ?? {};
      const bossConfig = detail.boss_config ? {
        ...(previous.BossConfig ?? {}), ID: Number(detail.id), Name: localize(bossConfigRaw.hard_name, previous.BossConfig?.Name),
        BuffList: mazeBuffs(bossConfigRaw.buff_list, previous.BossConfig?.BuffList),
        BattleTarget: targetList(bossConfigRaw.challenge ?? [], previous.BossConfig?.BattleTarget),
        MazeBuff: mazeBuffs(bossConfigRaw.tag_list, previous.BossConfig?.MazeBuff),
        TurnLimit: Number(bossConfigRaw.countdown ?? 0), EventList: eventList(bossConfigRaw.event_id_list, bossConfigRaw.infinite_list),
      } : null;
      next[id] = { ...previous, ID: Number(id), ChallengeGroupType: "Peak", Name: name, PreLevel: pre, BossLevel: bossLevel, BossConfig: bossConfig };
      for (const [lang, td] of Object.entries(translations ?? {})) {
        if (!td) continue;
        addTranslation(next[id].Name, td.name, lang);
        for (const [translatedRows, convertedRows] of [[td.pre_level ?? [], next[id].PreLevel ?? []], [td.boss_level ? [td.boss_level] : [], next[id].BossLevel ? [next[id].BossLevel] : []]]) {
          translatedRows.forEach((row, index) => {
            const converted = convertedRows[index];
            addTranslation(converted?.Name, row.hard_name ?? row.name, lang);
            (row.challenge ?? []).forEach((target, targetIndex) => addTranslation(converted?.BattleTarget?.[targetIndex]?.Name, target.name, lang));
            (row.tag_list ?? row.buff_list ?? []).forEach((raw, buffIndex) => {
              addTranslation(converted?.MazeBuff?.[buffIndex]?.Name, raw.name, lang);
              addTranslation(converted?.MazeBuff?.[buffIndex]?.Desc, raw.desc ?? raw.description, lang);
            });
          });
        }
        const translatedBoss = td.boss_config;
        if (translatedBoss && next[id].BossConfig) {
          addTranslation(next[id].BossConfig.Name, translatedBoss.hard_name, lang);
          (translatedBoss.challenge ?? []).forEach((target, index) => addTranslation(next[id].BossConfig.BattleTarget?.[index]?.Name, target.name, lang));
          for (const [key, rows] of [["BuffList", translatedBoss.buff_list], ["MazeBuff", translatedBoss.tag_list]]) (rows ?? []).forEach((raw, index) => {
            addTranslation(next[id].BossConfig[key]?.[index]?.Name, raw.name, lang);
            addTranslation(next[id].BossConfig[key]?.[index]?.Desc, raw.desc ?? raw.description, lang);
          });
        }
      }
    }
  }
  const updated = details.length;
  if (!updated) throw new Error(`No usable ${category} records; app data was not changed`);
  if (dryRun) console.log(`Dry run: converted ${updated} Nanoka ${category} groups (${version ?? globalThis.nanokaSourceVersion}); app data not written.`);
  else {
    await writeFile(path.join(root, source.target), brotliCompressSync(Buffer.from(`${JSON.stringify(next)}\n`), { params: { [constants.BROTLI_PARAM_QUALITY]: 9 } }));
    console.log(`Updated ${updated} ${category.toUpperCase()} groups in data/${source.target} from Nanoka HSR ${version ?? globalThis.nanokaSourceVersion}.`);
  }
  process.exit(0);
}
if (category === "relic") {
  const slotNames = { "11": "HEAD", "12": "HAND" , "13": "BODY", "14": "FOOT", "15": "OBJECT", "16": "NECK" };
  const slotAliases = { HEAD: "HEAD", HANDS: "HAND", HAND: "HAND", BODY: "BODY", FEET: "FOOT", FOOT: "FOOT", ORB: "OBJECT", OBJECT: "OBJECT", ROPE: "NECK", NECK: "NECK" };
  const partType = (key, part) => slotAliases[String(part?.type ?? part?.slot ?? "").toUpperCase()] ?? slotNames[String(part?.id ?? key).slice(-2)] ?? slotAliases[String(key).toUpperCase()];
  const next = { ...old };
  for (const [id, item, detail, translations] of details) {
    const before = old[id] ?? {};
    const sourceParts = detail.parts ?? detail.items ?? detail.relics ?? {};
    const parts = { ...(before.Parts ?? {}) };
    const rows = Array.isArray(sourceParts) ? sourceParts.map((part) => [String(part.id ?? part.item_id ?? ""), part]) : Object.entries(sourceParts);
    for (const [key, raw] of rows) {
      const part = raw ?? {};
      const type = partType(key, part);
      if (!type) continue;
      const oldPart = parts[type] ?? {};
      const partId = Number(part.id ?? part.item_id ?? key) || 0;
      const items = part.data ?? part.items ?? part.rarity_data ?? oldPart.Data ?? null;
      let data = oldPart.Data;
      if (Array.isArray(items)) data = Object.fromEntries(items.map((entry) => {
        const itemId = Number(entry.id ?? entry.item_id ?? entry.ID);
        return [String(itemId), { ...(data?.[String(itemId)] ?? {}), ID: itemId, SetID: Number(id), Type: type, Rarity: entry.rarity ?? data?.[String(itemId)]?.Rarity ?? "CombatPowerRelicRarity5", MainAffixGroup: Number(entry.main_affix_group ?? data?.[String(itemId)]?.MainAffixGroup ?? 0), SubAffixGroup: Number(entry.sub_affix_group ?? data?.[String(itemId)]?.SubAffixGroup ?? 0), MaxLevel: Number(entry.max_level ?? data?.[String(itemId)]?.MaxLevel ?? 15), ExpType: Number(entry.exp_type ?? data?.[String(itemId)]?.ExpType ?? 0), ExpProvide: Number(entry.exp_provide ?? data?.[String(itemId)]?.ExpProvide ?? 0), CoinCost: Number(entry.coin_cost ?? data?.[String(itemId)]?.CoinCost ?? 0), Mode: entry.mode ?? data?.[String(itemId)]?.Mode ?? "BASIC" }];
      }));
      const name = part.name ?? part.item_name;
      const desc = part.desc ?? part.story ?? part.description;
      parts[type] = { ...oldPart, Type: type, Name: localize(name, oldPart.Name), Desc: localize(desc, oldPart.Desc), Image: oldPart.Image ?? { IconPath: `spriteoutput/itemicon/${partId}.webp`, ItemFigureIconPath: `spriteoutput/itemfigures/${partId}.webp` }, Data: data };
    }
    const srcSkills = detail.skills ?? detail.skill ?? item.skills ?? {};
    const skills = { ...(before.Skills ?? {}) };
    for (const [requirement, raw] of Object.entries(srcSkills)) {
      const skill = raw ?? {};
      const key = String(skill.require_num ?? skill.requirement ?? requirement).replace(/[^0-9]/g, "") || requirement;
      skills[key] = { ...(skills[key] ?? {}), RequireNum: Number(key), Desc: localize(skill.desc ?? skill.description, skills[key]?.Desc), AbilityName: skill.name ?? skill.ability_name ?? skills[key]?.AbilityName ?? "", Param: skill.param_list ?? skill.param ?? skills[key]?.Param ?? [], Bonus: skill.bonus ?? skills[key]?.Bonus ?? [] };
    }
    const itemName = item.name ?? item.en ?? detail.name;
    const detailName = detail.name ?? item.name ?? item.en;
    const figureId = Number(detail.icon_id ?? item.icon_id ?? before.DisplayItemID ?? 0);
    const displayItem = Number(detail.display_item_id ?? item.display_item_id ?? before.DisplayItemID ?? 0);
    next[id] = { ...before, ID: Number(id), Name: localize(detailName, localize(itemName, before.Name)), Image: before.Image ?? { SetIconPath: `spriteoutput/itemicon/${figureId}.webp`, SetIconFigurePath: `spriteoutput/itemfigures/${figureId}.webp` }, Release: before.Release ?? true, ReleaseVersion: detail.release_version ?? before.ReleaseVersion ?? "", IsPlanarSuit: Boolean(detail.is_planar_suit ?? item.is_planar_suit ?? before.IsPlanarSuit), DisplayItemID: displayItem, DisplayItemIDRarity4: Number(detail.display_item_id_rarity4 ?? before.DisplayItemIDRarity4 ?? displayItem), SkillList: Object.keys(skills).map(Number), Skills: skills, Parts: parts };
    for (const [lang, td] of Object.entries(translations ?? {})) {
      if (!td) continue;
      addTranslation(next[id].Name, td.name, lang);
      const translatedParts = td.parts ?? td.items ?? td.relics ?? {};
      const translatedRows = Array.isArray(translatedParts) ? translatedParts.map((part) => [String(part.id ?? part.item_id ?? ""), part]) : Object.entries(translatedParts);
      for (const [key, raw] of translatedRows) {
        const type = partType(key, raw);
        if (type) {
          addTranslation(next[id].Parts?.[type]?.Name, raw.name ?? raw.item_name, lang);
          addTranslation(next[id].Parts?.[type]?.Desc, raw.desc ?? raw.story ?? raw.description, lang);
        }
      }
      const localizedSkills = td.skills ?? td.skill ?? {};
      for (const [requirement, raw] of Object.entries(localizedSkills)) {
        const skillKey = String(raw?.require_num ?? raw?.requirement ?? requirement).replace(/[^0-9]/g, "") || requirement;
        addTranslation(next[id].Skills?.[skillKey]?.Desc, raw?.desc ?? raw?.description, lang);
        addTranslation(next[id].Skills?.[skillKey]?.AbilityName, raw?.name ?? raw?.ability_name, lang);
      }
    }
  }
  if (dryRun) console.log(`Dry run: converted ${details.length} Nanoka relic sets (${version ?? globalThis.nanokaSourceVersion}); app data not written.`);
  else {
    await writeFile(path.join(root, "relic.json.br"), brotliCompressSync(Buffer.from(`${JSON.stringify(next)}\n`), { params: { [constants.BROTLI_PARAM_QUALITY]: 9 } }));
    console.log(`Updated ${details.length} relic sets in data/relic.json.br from Nanoka HSR ${version ?? globalThis.nanokaSourceVersion}.`);
  }
  process.exit(0);
}
if (category === "monster") {
  const next = { ...old };
  const num = (value, fallback = 0) => Number.isFinite(Number(value)) ? Number(value) : fallback;
  const asset = (value, fallback) => value
    ? String(value).replace(/^SpriteOutput/i, "spriteoutput").replace(/\.png$/i, ".webp").toLowerCase()
    : fallback;
  let written = 0;
  for (const [id, item, detail, translations] of details) {
    const rootId = Number(detail.id ?? id);
    const rootOld = old[rootId] ?? {};
    const names = localize(detail.name ?? item.name ?? item.en, localize(item, rootOld.Name));
    for (const [lang, td] of Object.entries(translations ?? {})) if (td) addTranslation(names, td.name, lang);
    const image = asset(detail.image_path, rootOld.Image?.ImagePath ?? `spriteoutput/monsterfigure/monster_${rootId}.webp`);
    const children = Array.isArray(detail.child) && detail.child.length ? detail.child : [{ id: rootId }];
    for (const child of children) {
      const monsterId = Number(child.id ?? rootId);
      const previous = old[monsterId] ?? (monsterId === rootId ? rootOld : {});
      const childImage = asset(detail.image_path, previous.Image?.ImagePath ?? image);
      next[monsterId] = {
        ...previous,
        ID: monsterId,
        Name: names,
        EliteGroup: num(child.elite_group, num(detail.elite_group, previous.EliteGroup ?? 0)),
        HardLevelGroup: num(child.hard_level_group, num(detail.hard_level_group, previous.HardLevelGroup ?? 0)),
        StanceWeakList: child.stance_weak_list ?? detail.stance_weak_list ?? previous.StanceWeakList ?? [],
        Modify: {
          ...(previous.Modify ?? {}),
          AttackModifyRatio: num(child.attack_modify_ratio, previous.Modify?.AttackModifyRatio ?? 1),
          DefenceModifyRatio: num(child.defence_modify_ratio, previous.Modify?.DefenceModifyRatio ?? 1),
          HPModifyRatio: num(child.hp_modify_ratio, previous.Modify?.HPModifyRatio ?? 1),
          SpeedModifyRatio: num(child.speed_modify_ratio, previous.Modify?.SpeedModifyRatio ?? 1),
          StanceModifyRatio: num(child.stance_modify_ratio, previous.Modify?.StanceModifyRatio ?? 1),
          SpeedModifyValue: num(child.speed_modify_value, previous.Modify?.SpeedModifyValue ?? 0),
          StanceModifyValue: num(child.stance_modify_value, previous.Modify?.StanceModifyValue ?? 0),
        },
        Rank: previous.Rank ?? detail.rank ?? "",
        StanceCount: num(detail.stance_count, previous.StanceCount ?? 1),
        StanceType: detail.stance_type ?? previous.StanceType ?? null,
        Image: {
          ...(previous.Image ?? {}),
          IconPath: previous.Image?.IconPath ?? `spriteoutput/mostericon/monster_${rootId}.webp`,
          RoundIconPath: previous.Image?.RoundIconPath ?? `spriteoutput/monsterroundicon/monster_${rootId}.webp`,
          ImagePath: childImage,
          ManikinImagePath: previous.Image?.ManikinImagePath ?? `spriteoutput/monstermiddleicon/monster_${rootId}.webp`,
        },
        Base: {
          ...(previous.Base ?? {}),
          AttackBase: num(detail.attack_base, previous.Base?.AttackBase ?? 0),
          DefenceBase: num(detail.defence_base, previous.Base?.DefenceBase ?? 0),
          HPBase: num(detail.hp_base, previous.Base?.HPBase ?? 0),
          SpeedBase: num(detail.speed_base, previous.Base?.SpeedBase ?? 0),
          StanceBase: num(detail.stance_base, previous.Base?.StanceBase ?? 0),
          CriticalDamageBase: num(detail.critical_damage_base, previous.Base?.CriticalDamageBase ?? 0),
          StatusResistanceBase: num(detail.status_resistance_base, previous.Base?.StatusResistanceBase ?? 0),
          SpeedModifyValue: num(child.speed_modify_value, previous.Base?.SpeedModifyValue ?? 0),
          StanceModifyValue: num(child.stance_modify_value, previous.Base?.StanceModifyValue ?? 0),
          InitialDelayRatio: num(detail.initial_delay_ratio, previous.Base?.InitialDelayRatio ?? 1),
        },
        PhaseHPRatios: previous.PhaseHPRatios ?? [1],
      };
      written++;
    }
  }
  if (!written) throw new Error("No usable monster records; local app data was not changed");
  if (dryRun) console.log(`Dry run: converted ${written} Nanoka monster variants (${version ?? globalThis.nanokaSourceVersion}); app data not written.`);
  else {
    await writeFile(path.join(root, "monster.json.br"), brotliCompressSync(Buffer.from(`${JSON.stringify(next)}\n`), { params: { [constants.BROTLI_PARAM_QUALITY]: 9 } }));
    console.log(`Updated ${written} monster variants in data/monster.json.br from Nanoka HSR ${version ?? globalThis.nanokaSourceVersion}.`);
  }
  process.exit(0);
}
if (category !== "lightcone") throw new Error(`Nanoka ${category} converter is not implemented yet; local app data was left untouched.`);
const next = { ...old };
for (const [id, item, detail, translations] of details) {
  const previous = old[id] ?? {};
  const rarity = String(detail.rarity ?? item.rank ?? previous.Rarity ?? "");
  const rankMatch = rarity.match(/Rarity(\d+)/i);
  const refinement = detail.refinements ?? {};
  const sourceStats = Array.isArray(detail.stats) ? detail.stats : Object.values(detail.stats ?? {});
  const stats = Object.fromEntries(sourceStats.map((stat, index) => {
    const promotion = Number(stat.promotion ?? index);
    return [String(promotion), {
      Promotion: promotion,
      PlayerLevelRequire: Number(stat.player_level_require ?? 0),
      WorldLevelRequire: Number(stat.world_level_require ?? 0),
      MaxLevel: Number(stat.max_level ?? 0),
      BaseHP: Number(stat.base_hp ?? 0), BaseHPAdd: Number(stat.base_hp_add ?? 0),
      BaseAttack: Number(stat.base_attack ?? 0), BaseAttackAdd: Number(stat.base_attack_add ?? 0),
      BaseDefence: Number(stat.base_defence ?? 0), BaseDefenceAdd: Number(stat.base_defence_add ?? 0),
    }];
  }));
  const oldSkill = previous.Skills ?? {};
  const level = Object.fromEntries(Object.entries(refinement.level ?? {}).map(([key, row]) => [key, {
    Level: Number(key), Param: row.param_list ?? [], Bonus: oldSkill.Level?.[key]?.Bonus ?? [],
  }]));
  const names = { ...(previous.Name ?? {}), ...(item.en ? { en: item.en } : {}), ...(item.zh ? { cn: item.zh, cht: item.zh } : {}), ...(item.ja ? { jp: item.ja } : {}), ...(item.ko ? { kr: item.ko } : {}) };
  next[id] = {
    ...previous, ID: Number(id), Release: true, Name: names,
    Desc: localize(detail.desc, previous.Desc), Rarity: rankMatch ? `CombatPowerLightconeRarity${rankMatch[1]}` : rarity,
    BaseType: detail.base_type ?? item.baseType ?? previous.BaseType,
    MaxPromotionLevel: 6, MaxRank: Math.max(1, Object.keys(level).length),
    Skills: { ...oldSkill, ID: Number(id), Name: localize(refinement.name, oldSkill.Name), Desc: localize(refinement.desc, oldSkill.Desc), AbilityName: refinement.name ?? oldSkill.AbilityName ?? "", Level: { ...(oldSkill.Level ?? {}), ...level } },
    Image: previous.Image ?? { ThumbnailPath: `spriteoutput/lightconemediumicon/${id}.webp`, ImagePath: `spriteoutput/lightconemaxfigures/${id}.webp`, IconPath: `spriteoutput/itemicon/lightconeicons/${id}.webp`, FigureIconPath: `spriteoutput/itemfigures/lightcone/${id}.webp` },
    Stats: { ...(previous.Stats ?? {}), ...stats },
  };
  for (const [lang, td] of Object.entries(translations ?? {})) {
    if (!td) continue;
    addTranslation(next[id].Name, td.name, lang);
    addTranslation(next[id].Desc, td.desc ?? td.description, lang);
    addTranslation(next[id].Skills.Name, td.refinements?.name, lang);
    addTranslation(next[id].Skills.Desc, td.refinements?.desc ?? td.refinements?.description, lang);
  }
}
if (dryRun) console.log(`Dry run: converted ${details.length} Nanoka light cones (${version ?? globalThis.nanokaSourceVersion}); app data not written.`);
else {
  await writeFile(path.join(root, "lightcone.json.br"), brotliCompressSync(Buffer.from(`${JSON.stringify(next)}\n`), { params: { [constants.BROTLI_PARAM_QUALITY]: 9 } }));
  console.log(`Updated ${details.length} light cones in data/lightcone.json.br from Nanoka HSR ${version ?? globalThis.nanokaSourceVersion}.`);
}
