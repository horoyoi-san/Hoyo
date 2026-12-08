# Stellaron SRTools

![Next.js](https://img.shields.io/badge/Next.js-black?style=for-the-badge&logo=next.js&logoColor=white)
![Bun](https://img.shields.io/badge/Bun-%23000000.svg?style=for-the-badge&logo=bun&logoColor=white)
![TypeScript](https://img.shields.io/badge/TypeScript-007ACC?style=for-the-badge&logo=typescript&logoColor=white)
![License](https://img.shields.io/badge/License-MIT-blue?style=for-the-badge)

**Stellaron SRTools** is a modern toolkit for Honkai: Star Rail, built with **Next.js** and **Bun.js**.

---

## Live Sites

The application is deployed and available at the following URLs:

| Role | URL |
| :--- | :--- |
| **Main Site** | [SRTools.punklorde.org](https://SRTools.punklorde.org) |

---

## Key Features

* **Optimized Performance:** Leveraging Bun for dependency management, scripting, and development server speed.
* **Next.js App Router:** Modern routing and data fetching using the latest Next.js architecture.
* **Server-Side Rendering (SSR):** Enhanced SEO and faster initial load times for improved user experience.
* **Robust Type Safety:** Built with TypeScript for reliable and maintainable code.
* **Modular Design:** Clean separation of concerns with reusable components and utilities.

## Technology Stack

* **Frontend Framework:** [Next.js 15](https://nextjs.org/) (React)
* **Runtime & Package Manager:** [Bun](https://bun.sh/)
* **Language:** TypeScript
* **Styling:** (Tailwind CSS, DaisyUI)
* **State Management:** (Zustand)

---

## Prerequisites

Ensure you have **Bun** installed on your system.

Install Bun (macOS, WSL, Linux):

```bash
curl -fsSL [https://bun.sh/install](https://bun.sh/install) | bash
```

## Development

```bash
bun install
```

```bash
bun run dev
```

```bash
bun run build
bun run start
```

## Data transport

`/api/data/:name` serves the brotli files in `data/` as they are; nothing is split or
packed here. `data/` is a copy of `full/brotli/` from SRTools-converter (see its README), which
already writes the views the first screen needs: `metadata_core` and `metadata_stage` (the
battle-only `Stage` records), `avatar_index` (the avatar list without skills, eidolons or full
skill trees) and one `avatar_detail/<id>` per avatar. A file in a subfolder is served as
`<folder>_<file>`, so `avatar_detail/1001.json.br` is `/api/data/avatar_detail_1001`.

### Data file map

| File or folder | What it contains | How it is updated |
| --- | --- | --- |
| `avatar_index.json.br`, `avatar_detail/` | Character list and full per-character stats, skills, traces, and eidolons | `bun run update:characters:nanoka` |
| `lightcone.json.br` | Light Cone names, stats, ability ranks, and asset paths | `bun run update:lightcone:nanoka` |
| `relic.json.br` | Relic set bonuses, parts, and asset paths | `bun run update:relic:nanoka` |
| `monster.json.br` | Monster stats, weaknesses, variants, and asset paths | `bun run update:monster:nanoka` |
| `moc.json.br`, `pf.json.br`, `as.json.br`, `peak.json.br` | MOC, Pure Fiction, Apocalyptic Shadow, and Anomaly Arbitration schedules, floors, buffs, and enemy waves | Matching `update:*:nanoka` command |
| `metadata_core.json.br` | Shared game metadata: paths/elements, relic affixes, skill caps, and difficulty/elite stat multipliers | SRTools-converter; not one of the Nanoka pages linked above |
| `metadata_stage.json.br` | Battle stage names and stage records, loaded separately because it is large | SRTools-converter |
| `changelog.json` | Stellaron SRTools app change log shown in the UI | Maintained with app changes; not game data |
| `avatar.json.br`, `metadata.json.br` | Older full converter exports; the current client reads the split index/detail and core/stage datasets instead | Not used by the current client; removable after confirming no external tooling depends on them |
| `emoji.json.br` | Emoji data file | No current client reference was found under `src/`; currently appears unused |

Nanoka feeds update the categories listed above, but do not contain shared game metadata or the app's own changelog. Those remain converter/app-maintained data.

To update all game data: run the converter, then copy `convert/full/brotli/` over `data/`
(keep `changelog.json`) and delete `avatar.json.br` and `metadata.json.br`: the whole documents
are only the source of the views, and the client never requests them.

To refresh character data from Nanoka's public HSR JSON feed, run `bun run update:characters:nanoka`.
This defaults to the newest test build; add `-- --version=live` to use production data, or add
`--dry-run` to preview the number of records before writing. This updates `avatar_index.json.br`
and character detail files only; other game data remains sourced from the converter. Nanoka's
updater imports English plus Nanoka's Chinese, Japanese, and Korean detail feeds. These are mapped
to the app's `en`, `cn`/`cht`, `jp`, and `kr` fields. Nanoka currently does not publish the other
locales offered by the app (`vi`, `de`, `es`, `fr`, `id`, `pt`, `ru`, `th`); existing translations
for those locales are preserved, and new or untranslated text falls back to English.
The character data is provided by [Nanoka](https://hsr.nanoka.cc/) through its public JSON feed.

Nanoka also publishes feeds for [Light Cones](https://hsr.nanoka.cc/lightcone), [Relics](https://hsr.nanoka.cc/relic), [Monsters](https://hsr.nanoka.cc/monster), and endgame: [Memory of Chaos](https://hsr.nanoka.cc/maze), [Pure Fiction](https://hsr.nanoka.cc/story), [Apocalyptic Shadow](https://hsr.nanoka.cc/boss), and [Anomaly Arbitration](https://hsr.nanoka.cc/peak). Schema-aware update commands convert each supported feed into the app's corresponding `.json.br` dataset.

```bash
bun run update:lightcone:nanoka
bun run update:relic:nanoka
bun run update:monster:nanoka
bun run update:moc:nanoka
bun run update:pf:nanoka
bun run update:as:nanoka
bun run update:aa:nanoka
```

All Nanoka commands default to the latest test feed (currently 4.7.55). Add `-- --version=live` to select the production feed, or `-- --dry-run` to fetch and convert without writing app data. `update:characters:nanoka` remains the schema-aware Avatar importer.

Data responses revalidate using content ETags instead of timestamp cache-busting.
In development the original files are served and changes are checked per dataset.

Run `bun run test` for lightweight data/battle/persistence regression tests.

## Maintaining battle rules

* `src/helper/battleConfig.ts`: pure, typed rules, with one entry point per mode:
  `deriveMocConfig`, `derivePfConfig`, `deriveAsConfig`, `derivePeakConfig`, and
  `fillTheoryCraftHP`. Change a mode's rules in its function; shared helpers only
  handle side selection, stage-to-monster mapping, and unchanged-result checks.
* `src/lib/battleConfigSync.ts`: store subscriptions and one explicit case per
  mode. Add a new mode's config/data dependency, calculator, and setter here.
  Do not put buffs, cycle limits, or enemy calculation in this file or the modal.
* `bun test tests/battleConfig.test.mjs`: focused regressions, no browser needed.
