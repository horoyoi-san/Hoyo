"use client";

import Image from "next/image";
import { useEffect, useMemo, useState } from "react";
import { useRouter } from "next/navigation";
import { useTranslations } from "next-intl";
import { toast } from "react-toastify";
import { mappingRelicSlot, mappingStats } from "@/constant/constant";
import useDetailDataStore from "@/stores/detailDataStore";
import useLocaleStore from "@/stores/localeStore";
import useRelicMakerStore from "@/stores/relicMakerStore";
import useRelicInventoryStore, { isRelicInventorySlot } from "@/stores/relicInventoryStore";
import { useShallow } from "zustand/react/shallow";
import { calcAffixBonus, getLocaleName, randomPartition, randomStep, replaceByParam } from "@/helper";
import { slotIconMap } from "@/components/card/relicCard";
import type { RelicStore } from "@/types";

type RolledStat = {
    affixId: string;
    property: string;
    rollCount: number;
    stepCount: number;
};

const MAX_SELECTED_SUB_STATS = 4;

const getRelicStatLabel = (property: string) => {
    const stat = mappingStats[property];
    if (!stat) return property;
    if (stat.unit === "%" && ["HP", "ATK", "DEF"].includes(stat.name)) return `${stat.name} Percentage`;
    return stat.name;
};

export default function RelicMakerPage() {
    const router = useRouter();
    const transI18n = useTranslations("DataPage");
    const locale = useLocaleStore((state) => state.locale);
    const { mapRelicSet, mainAffix, subAffix } = useDetailDataStore(
        useShallow((state) => ({
            mapRelicSet: state.mapRelicSet,
            mainAffix: state.mainAffix,
            subAffix: state.subAffix,
        }))
    );
    const inventoryRelics = useRelicInventoryStore((state) => state.relics);
    const [isSettingsOpen, setIsSettingsOpen] = useState(false);
    const [selectedSubStatIds, setSelectedSubStatIds] = useState<string[]>([]);
    const [hasChangedSubStats, setHasChangedSubStats] = useState(false);
    const [rolledStats, setRolledStats] = useState<RolledStat[] | null>(null);
    const editInstanceId = typeof window === "undefined"
        ? undefined
        : new URLSearchParams(window.location.search).get("edit") || undefined;
    const {
        selectedRelicSlot,
        selectedRelicSet,
        setSelectedRelicSlot,
        setSelectedRelicSet,
        selectedMainStat,
        setSelectedMainStat,
        setSelectedRelicLevel,
        setListSelectedSubStats,
        resetSubStat,
        resetHistory,
    } = useRelicMakerStore(
        useShallow((state) => ({
            selectedRelicSlot: state.selectedRelicSlot,
            selectedRelicSet: state.selectedRelicSet,
            setSelectedRelicSlot: state.setSelectedRelicSlot,
            setSelectedRelicSet: state.setSelectedRelicSet,
            selectedMainStat: state.selectedMainStat,
            setSelectedMainStat: state.setSelectedMainStat,
            setSelectedRelicLevel: state.setSelectedRelicLevel,
            setListSelectedSubStats: state.setListSelectedSubStats,
            resetSubStat: state.resetSubStat,
            resetHistory: state.resetHistory,
        }))
    );
    const showSettings = isSettingsOpen || (Boolean(editInstanceId) && Boolean(selectedRelicSet));
    const editRelic = editInstanceId
        ? inventoryRelics.find((relic) => relic.instanceId === editInstanceId)
        : undefined;
    const { addRelic, removeRelic } = useRelicInventoryStore(
        useShallow((state) => ({
            addRelic: state.addRelic,
            removeRelic: state.removeRelic,
        }))
    );

    const relicSets = useMemo(
        () => Object.entries(mapRelicSet)
            .filter(([, set]) => Object.keys(set.Parts).length > 0)
            .sort(([, a], [, b]) => Number(a.IsPlanarSuit) - Number(b.IsPlanarSuit)),
        [mapRelicSet]
    );
    const cavernSets = relicSets.filter(([, set]) => !set.IsPlanarSuit);
    const planarSets = relicSets.filter(([, set]) => set.IsPlanarSuit);
    const displayedSetId = selectedRelicSet || cavernSets[0]?.[0] || planarSets[0]?.[0] || "";
    const selectedSet = mapRelicSet[displayedSetId];
    const availableParts = selectedSet
        ? Object.entries(selectedSet.Parts).flatMap(([partKey, part]) => {
            const slot = Object.entries(mappingRelicSlot).find(([, key]) => key === partKey)?.[0];
            return slot ? [{ slot, partKey, part }] : [];
        }).sort((a, b) => Number(a.slot) - Number(b.slot))
        : [];
    const featuredPart = availableParts.find(({ slot }) => slot === selectedRelicSlot) ?? availableParts[0];
    const selectedPart = selectedSet?.Parts[mappingRelicSlot[selectedRelicSlot]];
    const mainStatOptions = Object.entries(mainAffix[`5${selectedRelicSlot}`] || {});
    const selectedMainProperty = mainAffix[`5${selectedRelicSlot}`]?.[selectedMainStat]?.Property;
    const subStatOptions = Object.entries(subAffix["5"] || {}).filter(
        ([, affix], index, entries) => affix.Property !== selectedMainProperty &&
            entries.findIndex(([, candidate]) => candidate.Property === affix.Property) === index
    );
    const existingRolledStats = editRelic?.sub_affixes.map((sub) => {
        const affixId = String(sub.sub_affix_id);
        return {
            affixId,
            property: subAffix["5"]?.[affixId]?.Property || "",
            rollCount: sub.count,
            stepCount: sub.step,
        };
    });
    const displayedRolledStats = rolledStats ?? existingRolledStats ?? null;
    const displayedSubStatIds = hasChangedSubStats
        ? selectedSubStatIds
        : editRelic?.sub_affixes.map((sub) => String(sub.sub_affix_id)) ?? selectedSubStatIds;

    useEffect(() => {
        const querySlot = new URLSearchParams(window.location.search).get("slot");
        if (editInstanceId && !editRelic) {
            toast.error(transI18n("noRelicInventory"));
            router.replace(`/relic-picker?slot=${querySlot || "1"}`, { scroll: false });
            return;
        }

        const slot = editRelic?.slot
            ?? (querySlot && ["1", "2", "3", "4", "5", "6"].includes(querySlot) ? querySlot : "1");
        setSelectedRelicSlot(slot);
        resetSubStat();
        resetHistory(null);
        setSelectedRelicSet(editRelic ? String(editRelic.relic_set_id) : "");
        setSelectedMainStat(editRelic ? String(editRelic.main_affix_id) : "");
        setSelectedRelicLevel(editRelic?.level ?? 15);
        if (editRelic) {
            setListSelectedSubStats(editRelic.sub_affixes.map((sub) => {
                const affixId = String(sub.sub_affix_id);
                return {
                    affixId,
                    property: subAffix["5"]?.[affixId]?.Property || "",
                    rollCount: sub.count,
                    stepCount: sub.step,
                };
            }));
        }
    }, [editInstanceId, editRelic, inventoryRelics, resetHistory, resetSubStat, router, setListSelectedSubStats, setSelectedMainStat, setSelectedRelicLevel, setSelectedRelicSet, setSelectedRelicSlot, subAffix, transI18n]);

    const selectPart = (slot: string) => {
        setSelectedRelicSlot(slot);
        setSelectedRelicSet(displayedSetId);
        setSelectedMainStat("");
        setSelectedRelicLevel(15);
        resetSubStat();
        resetHistory(null);
        setSelectedSubStatIds([]);
        setHasChangedSubStats(false);
        setRolledStats([]);
        setIsSettingsOpen(true);
    };

    const toggleSubStat = (affixId: string) => {
        setHasChangedSubStats(true);
        setRolledStats([]);
        setSelectedSubStatIds((selected) => {
            const current = hasChangedSubStats ? selected : displayedSubStatIds;
            if (current.includes(affixId)) return current.filter((id) => id !== affixId);
            return current.length < MAX_SELECTED_SUB_STATS ? [...current, affixId] : current;
        });
    };

    const randomizeStats = () => {
        const mainOptions = mainStatOptions;
        if (mainOptions.length === 0) return;
        const mainStatId = selectedMainStat || mainOptions[Math.floor(Math.random() * mainOptions.length)][0];
        const mainProperty = mainAffix[`5${selectedRelicSlot}`]?.[mainStatId]?.Property;
        const candidates = Object.entries(subAffix["5"] || {}).filter(
            ([, affix], index, entries) => affix.Property !== mainProperty &&
                entries.findIndex(([, candidate]) => candidate.Property === affix.Property) === index
        );
        const chosen: RolledStat[] = [];

        while (chosen.length < 4 && candidates.length > 0) {
            const [affixId, affix] = candidates.splice(Math.floor(Math.random() * candidates.length), 1)[0];
            chosen.push({ affixId, property: affix.Property, rollCount: 0, stepCount: 0 });
        }

        if (chosen.length !== 4) {
            toast.error(transI18n("pleaseSelectAllOptions"));
            return;
        }

        setSelectedMainStat(mainStatId);
        setSelectedSubStatIds(chosen.map(({ affixId }) => affixId));
        setHasChangedSubStats(true);
        setRolledStats(chosen);
        setListSelectedSubStats(chosen);
        resetHistory(null);
    };

    const randomizeUpgrade = () => {
        if (mainStatOptions.length === 0) return;

        const mainStatId = selectedMainStat || mainStatOptions[Math.floor(Math.random() * mainStatOptions.length)][0];
        const mainProperty = mainAffix[`5${selectedRelicSlot}`]?.[mainStatId]?.Property;
        const affixMap = subAffix["5"] || {};
        let baseStats = displayedRolledStats?.length === 4
            ? displayedRolledStats.map((stat) => ({ ...stat, rollCount: 0, stepCount: 0 }))
                .filter((stat) => stat.property !== mainProperty)
            : [];
        if (baseStats.length !== 4) {
            const candidates = Object.entries(affixMap).filter(
                ([, affix], index, entries) => affix.Property !== mainProperty &&
                    entries.findIndex(([, candidate]) => candidate.Property === affix.Property) === index
            );
            baseStats = displayedSubStatIds
                .map((affixId) => affixMap[affixId] ? {
                    affixId,
                    property: affixMap[affixId].Property,
                    rollCount: 0,
                    stepCount: 0,
                } : null)
                .filter((stat): stat is NonNullable<typeof stat> => stat !== null && stat.property !== mainProperty);
            while (baseStats.length < 4 && candidates.length > 0) {
                const randomIndex = Math.floor(Math.random() * candidates.length);
                const [affixId, affix] = candidates.splice(randomIndex, 1)[0];
                if (baseStats.some((stat) => stat.property === affix.Property)) continue;
                baseStats.push({ affixId, property: affix.Property, rollCount: 0, stepCount: 0 });
            }
        }

        if (baseStats.length !== 4) {
            toast.error(transI18n("pleaseSelectAllOptions"));
            return;
        }

        const rolls = randomPartition(9, baseStats.length);
        const nextStats = baseStats.map((stat, index) => ({
            ...stat,
            rollCount: rolls[index],
            stepCount: randomStep(rolls[index]),
        }));
        setSelectedMainStat(mainStatId);
        setSelectedSubStatIds(nextStats.map(({ affixId }) => affixId));
        setHasChangedSubStats(true);
        setRolledStats(nextStats);
        setListSelectedSubStats(nextStats);
        resetHistory(null);
    };

    const adjustSubStatRoll = (affixId: string, change: number) => {
        if (!displayedRolledStats) return;

        const nextStats = displayedRolledStats.map((stat) => {
            if (stat.affixId !== affixId) return stat;
            const rollCount = Math.max(0, stat.rollCount + change);
            return {
                ...stat,
                rollCount,
                stepCount: Math.min(stat.stepCount, rollCount * 2),
            };
        });
        setRolledStats(nextStats);
        setListSelectedSubStats(nextStats);
    };

    const saveRelic = () => {
        const relicSetId = selectedRelicSet || displayedSetId;
        if (!isRelicInventorySlot(selectedRelicSlot) || !relicSetId || !selectedMainStat || displayedRolledStats?.length !== 4) {
            toast.error(transI18n("pleaseSelectAllOptions"));
            return;
        }

        const relic: RelicStore = {
            level: editRelic?.level ?? 15,
            relic_id: Number(`6${relicSetId}${selectedRelicSlot}`),
            relic_set_id: Number(relicSetId),
            main_affix_id: Number(selectedMainStat),
            sub_affixes: displayedRolledStats.map((sub) => ({
                sub_affix_id: Number(sub.affixId),
                count: sub.rollCount,
                step: sub.stepCount,
            })),
        };
        if (editInstanceId) removeRelic(editInstanceId);
        addRelic(selectedRelicSlot, relic);
        toast.success(transI18n("relicSavedSuccessfully"));
        router.push(`/relic-picker?slot=${selectedRelicSlot}`, { scroll: false });
    };

    const handleBack = () => {
        if (showSettings && !editInstanceId) {
            setIsSettingsOpen(false);
            return;
        }
        router.push(`/relic-picker?slot=${selectedRelicSlot}`, { scroll: false });
    };

    return (
        <main className="bg-ambient-mesh fixed inset-0 z-[90] overflow-hidden text-white">
            {!showSettings && <header className="absolute inset-x-0 top-0 z-20 flex h-[104px] items-center border-b border-white/10 bg-slate-950/45 px-8 backdrop-blur-md">
                <div className="w-[27%] min-w-64">
                    <div className="flex items-center gap-3">
                        <Image src="/theme/icon/misc/IconAvatarRelic.png" alt="" width={48} height={48} unoptimized className="h-12 w-12 object-contain" />
                        <div>
                            <p className="text-base font-semibold text-amber-200">Synthesize</p>
                            <p className="mt-0.5 text-lg font-semibold">Relic Crafting</p>
                        </div>
                    </div>
                </div>
                <div className="flex-1" />
                <div className="flex w-[27%] min-w-64 justify-end">
                    <button
                        type="button"
                        aria-label={transI18n("cancel")}
                        onClick={handleBack}
                        className="flex h-12 w-12 items-center justify-center transition-colors hover:bg-white/10"
                    >
                        <Image src="/theme/icon/misc/BtnCloseIcon.webp" alt="" width={38} height={38} unoptimized className="h-9 w-9 object-contain" />
                    </button>
                </div>
            </header>}

            <section
                className={`absolute inset-x-0 bottom-0 ${showSettings ? "top-0 overflow-hidden" : "top-[104px] overflow-hidden"}`}
                style={showSettings ? { backgroundImage: "radial-gradient(ellipse at 46% 48%, rgba(190, 139, 110, 0.2), transparent 43%), radial-gradient(ellipse at 84% 64%, rgba(31, 125, 105, 0.18), transparent 40%)" } : undefined}
            >
                {showSettings ? (
                    <div className="grid h-full min-h-0 grid-cols-1 lg:grid-cols-[minmax(340px,27vw)_minmax(0,1fr)]">
                        <aside className="flex min-h-0 flex-col items-center justify-center gap-5 px-8 py-8 text-center">
                            {selectedPart && (
                                <div className="flex h-[min(27vw,300px)] w-[min(27vw,300px)] items-center justify-center rounded-full border border-amber-200/30 bg-[radial-gradient(circle,#f5c67b_0%,#d69d58_58%,rgba(70,51,54,0.22)_59%,transparent_72%)] shadow-[0_0_40px_rgba(236,191,121,0.2)]">
                                    <Image
                                        src={`${process.env.CDN_URL}/${selectedPart.Image.ItemFigureIconPath || selectedPart.Image.IconPath}`}
                                        alt={getLocaleName(locale, selectedPart.Name)}
                                        width={240}
                                        height={240}
                                        unoptimized
                                        className="h-[72%] w-[72%] object-contain drop-shadow-[0_10px_24px_rgba(0,0,0,0.5)]"
                                    />
                                </div>
                            )}
                            <div>
                                <p className="text-xl font-semibold">{selectedSet ? getLocaleName(locale, selectedSet.Name) : ""}</p>
                                <p className="mt-1 text-lg text-white/70">{transI18n(slotIconMap[selectedRelicSlot]?.key || "HEAD")}</p>
                            </div>
                        </aside>

                        <div className="flex min-h-0 flex-col gap-3 overflow-y-auto px-5 py-5 sm:px-8 lg:px-10 lg:pb-6 lg:pt-[86px]">
                            <div className="shrink-0">
                                <h1 className="flex items-center justify-center gap-3 text-3xl font-semibold sm:text-4xl">
                                    {transI18n("statsSelection")}
                                    <span aria-label="Info" title={transI18n("statsSelection")} className="text-2xl text-white/80">ⓘ</span>
                                </h1>
                                <div className="mt-2 h-px w-full bg-white/40" />
                            </div>
                            <section className="shrink-0 overflow-hidden border border-white/20 bg-slate-950/30">
                                <h2 className="bg-white/15 px-3 py-1.5 text-center text-xl font-semibold sm:text-2xl">{transI18n("mainStat")}</h2>
                                <div className="grid grid-cols-1 gap-3 p-4 sm:grid-cols-2 xl:grid-cols-3">
                                    {mainStatOptions.map(([affixId, affix]) => {
                                        const isSelected = selectedMainStat === affixId;
                                        return (
                                            <button
                                                key={affixId}
                                                type="button"
                                                aria-pressed={isSelected}
                                                onClick={() => {
                                                    setSelectedMainStat(affixId);
                                                    setHasChangedSubStats(true);
                                                    setRolledStats([]);
                                                    setSelectedSubStatIds((ids) => (
                                                        (hasChangedSubStats ? ids : displayedSubStatIds).filter(
                                                            (id) => subAffix["5"]?.[id]?.Property !== affix.Property
                                                        )
                                                    ));
                                                }}
                                                className={`flex min-h-12 items-center justify-between gap-3 border border-white/35 px-3 py-2 text-left text-lg font-medium transition sm:text-xl ${
                                                    isSelected
                                                        ? "bg-amber-300/10 text-white"
                                                        : "bg-black/15 text-white/80 hover:border-white/65"
                                                }`}
                                            >
                                                <span>{getRelicStatLabel(affix.Property)}</span>
                                                <span className={`h-5 w-5 shrink-0 rounded-full border ${
                                                    isSelected ? "border-amber-300 bg-amber-300 shadow-[inset_0_0_0_3px_rgba(15,23,42,1)]" : "border-white/35"
                                                }`} />
                                            </button>
                                        );
                                    })}
                                </div>
                            </section>

                            <section className="shrink-0 overflow-hidden border border-white/20 bg-slate-950/30">
                                <h2 className="bg-white/15 px-3 py-1.5 text-center text-xl font-semibold sm:text-2xl">
                                    {transI18n("subStats")} ({displayedSubStatIds.length}/{MAX_SELECTED_SUB_STATS})
                                </h2>
                                <div className="grid grid-cols-1 gap-3 p-4 sm:grid-cols-2 xl:grid-cols-3">
                                    {subStatOptions.map(([affixId, affix]) => {
                                        const isSelected = displayedSubStatIds.includes(affixId);
                                        const isLimitReached = displayedSubStatIds.length >= MAX_SELECTED_SUB_STATS && !isSelected;
                                        return (
                                            <button
                                                key={affixId}
                                                type="button"
                                                aria-pressed={isSelected}
                                                disabled={isLimitReached}
                                                onClick={() => toggleSubStat(affixId)}
                                                className={`flex min-h-12 items-center justify-between gap-3 border border-white/35 px-3 py-2 text-left text-lg font-medium transition sm:text-xl ${
                                                    isSelected
                                                        ? "bg-amber-300/10 text-white"
                                                        : "bg-black/15 text-white/80 hover:border-white/65 disabled:cursor-not-allowed disabled:opacity-40"
                                                }`}
                                            >
                                            <span>{getRelicStatLabel(affix.Property)}</span>
                                                <span className={`flex h-5 w-5 shrink-0 items-center justify-center border ${
                                                    isSelected ? "border-amber-300 bg-amber-300 text-black" : "border-white/35"
                                                }`}>{isSelected ? "✓" : ""}</span>
                                            </button>
                                        );
                                    })}
                                </div>
                            </section>

                            {displayedRolledStats && displayedRolledStats.length > 0 && (
                                <section className="shrink-0 rounded-xl border border-white/10 bg-black/20 p-3">
                                    <h2 className="mb-2 text-center text-base font-bold">{transI18n("subStats")}</h2>
                                    <div className="grid grid-cols-1 gap-2 sm:grid-cols-2 xl:grid-cols-4">
                                        {displayedRolledStats.map((sub) => {
                                            const stat = mappingStats[sub.property];
                                            const value = calcAffixBonus(subAffix["5"]?.[sub.affixId], sub.stepCount, sub.rollCount);
                                            return (
                                                <div key={sub.affixId} className="rounded-lg border border-white/15 bg-black/25 px-3 py-2">
                                                    <div className="flex items-center justify-between gap-2 text-sm font-semibold">
                                                        <span>{stat ? `${stat.name}${stat.unit}` : sub.property}</span>
                                                        <div className="flex items-center gap-1">
                                                            <button
                                                                type="button"
                                                                aria-label={`${transI18n("downRoll")} ${stat?.name || sub.property}`}
                                                                disabled={sub.rollCount === 0}
                                                                onClick={() => adjustSubStatRoll(sub.affixId, -1)}
                                                                className="flex h-6 w-6 items-center justify-center rounded border border-white/20 text-xs hover:bg-white/10 disabled:opacity-40"
                                                            >
                                                                −
                                                            </button>
                                                            <span className="min-w-14 text-center font-mono text-amber-200">+{value}{stat?.unit || ""}</span>
                                                            <button
                                                                type="button"
                                                                aria-label={`${transI18n("upRoll")} ${stat?.name || sub.property}`}
                                                                onClick={() => adjustSubStatRoll(sub.affixId, 1)}
                                                                className="flex h-6 w-6 items-center justify-center rounded border border-white/20 text-xs hover:bg-white/10"
                                                            >
                                                                +
                                                            </button>
                                                        </div>
                                                    </div>
                                                    <p className="mt-1 text-xs text-white/55">R: {sub.rollCount} · S: {sub.stepCount}</p>
                                                </div>
                                            );
                                        })}
                                    </div>
                                </section>
                            )}

                            <div className="mt-auto flex shrink-0 flex-wrap items-center justify-center gap-3 pb-1 pt-4">
                                <button
                                    type="button"
                                    onClick={handleBack}
                                    className="btn h-14 min-h-0 min-w-[220px] rounded-full border border-white/80 bg-white px-10 text-xl font-semibold text-slate-950 shadow-sm hover:bg-white/90"
                                >
                                    {transI18n("cancel")}
                                </button>
                                <div className="flex flex-wrap justify-center gap-3">
                                <button
                                    type="button"
                                    onClick={randomizeStats}
                                    className="btn h-14 min-h-0 rounded-full border border-white/50 bg-slate-900/30 px-6 text-base text-white hover:bg-white/10"
                                >
                                    {transI18n("randomizeStats")}
                                </button>
                                <button
                                    type="button"
                                    onClick={randomizeUpgrade}
                                    className="btn h-14 min-h-0 rounded-full border border-white/50 bg-slate-900/30 px-6 text-base text-white hover:bg-white/10"
                                >
                                    {transI18n("randomizeRolls")}
                                </button>
                                <button
                                    type="button"
                                    onClick={saveRelic}
                                    disabled={displayedRolledStats?.length !== 4}
                                    className="btn h-14 min-h-0 min-w-[220px] rounded-full border border-white/80 bg-white px-10 text-xl font-semibold text-slate-950 shadow-sm hover:bg-white/90 disabled:opacity-40"
                                >
                                    {transI18n("save")}
                                </button>
                                </div>
                            </div>
                        </div>
                    </div>
                ) : (
                    <div className="grid h-full min-h-0 grid-cols-1 lg:grid-cols-[minmax(400px,26.5vw)_minmax(0,1fr)]">
                        <aside className="scrollbar-hidden min-h-0 space-y-5 overflow-y-auto border-r border-white/20 bg-slate-950/15 px-6 pb-24 pt-6">
                            {[
                                { title: "◆  Cavern Relic Synthesis", sets: cavernSets },
                                { title: "◆  Planar Ornament Synthesis", sets: planarSets },
                            ].map(({ title, sets }) => sets.length > 0 && (
                                <section key={title}>
                                    <h2 className="mb-3 bg-white/55 px-2 py-1 text-base font-bold text-slate-950">{title}</h2>
                                    <div className="grid grid-cols-3 gap-x-3 gap-y-3">
                                        {sets.map(([setId, set]) => (
                                            <button
                                                key={setId}
                                                type="button"
                                                aria-pressed={displayedSetId === setId}
                                                title={getLocaleName(locale, set.Name)}
                                                onClick={() => setSelectedRelicSet(setId)}
                                                className={`relative flex min-h-[142px] min-w-0 flex-col items-center justify-center overflow-hidden border p-2 text-center transition ${
                                                    displayedSetId === setId
                                                        ? "border-2 border-amber-100 bg-amber-100/20 shadow-[0_0_18px_rgba(253,230,138,0.28)]"
                                                        : "border border-white/15 bg-gradient-to-b from-orange-200/20 to-amber-100/10 hover:border-white/45"
                                                }`}
                                            >
                                                <Image
                                                    src={`${process.env.CDN_URL}/${set.Image.SetIconPath}`}
                                                    alt=""
                                                    width={100}
                                                    height={100}
                                                    unoptimized
                                                    className="h-[102px] w-[102px] object-contain drop-shadow-[0_4px_8px_rgba(0,0,0,0.55)]"
                                                />
                                                <span className="mt-auto text-xs leading-none tracking-[0.12em] text-amber-300 drop-shadow-md">
                                                    ★★★★★
                                                </span>
                                                <span className="sr-only">{getLocaleName(locale, set.Name)}</span>
                                            </button>
                                        ))}
                                    </div>
                                </section>
                            ))}
                        </aside>

                        <section
                            className="relative flex min-h-0 flex-col overflow-y-auto bg-black/10 px-8 pb-8 pt-8 lg:overflow-hidden"
                            style={{ backgroundImage: "radial-gradient(ellipse at 24% 42%, rgba(193, 145, 180, 0.18), transparent 34%), radial-gradient(ellipse at 68% 52%, rgba(38, 136, 107, 0.2), transparent 38%), radial-gradient(ellipse at 92% 30%, rgba(211, 150, 62, 0.14), transparent 30%)" }}
                        >
                            {selectedSet && featuredPart ? (
                                <>
                                    <div className="grid min-h-0 flex-1 grid-cols-1 items-center gap-8 sm:grid-cols-[minmax(300px,0.42fr)_minmax(0,0.9fr)]">
                                        <div className="flex min-h-[300px] items-center justify-center">
                                            <div className="flex h-[min(30vw,320px)] w-[min(30vw,320px)] items-center justify-center rounded-full border border-amber-200/30 bg-[radial-gradient(circle,#f5c67b_0%,#d69d58_62%,rgba(70,51,54,0.22)_63%,transparent_72%)] shadow-[0_0_34px_rgba(236,191,121,0.18)]">
                                            <Image
                                                src={`${process.env.CDN_URL}/${featuredPart.part.Image.ItemFigureIconPath || featuredPart.part.Image.IconPath}`}
                                                alt={getLocaleName(locale, featuredPart.part.Name)}
                                                width={256}
                                                height={256}
                                                unoptimized
                                                className="h-[72%] w-[72%] object-contain drop-shadow-[0_10px_24px_rgba(0,0,0,0.5)]"
                                            />
                                            </div>
                                        </div>
                                        <div className="min-w-0">
                                            <h1 className="border-b border-white/25 pb-2 text-3xl font-medium tracking-wide sm:text-4xl">
                                                {getLocaleName(locale, selectedSet.Name)}
                                            </h1>
                                            <div className="mt-2 max-h-[30vh] space-y-0.5 overflow-y-auto text-2xl leading-[1.2] text-white/85">
                                                {Object.entries(selectedSet.Skills).map(([count, skill]) => (
                                                    <p key={count}>
                                                        <span className="font-semibold text-amber-200">
                                                            {transI18n("pieceBonus", { count })}
                                                        </span>{" "}
                                                        <span
                                                            dangerouslySetInnerHTML={{
                                                                __html: replaceByParam(getLocaleName(locale, skill.Desc), skill.Param || []),
                                                            }}
                                                        />
                                                    </p>
                                                ))}
                                            </div>
                                        </div>
                                    </div>

                                    <div className="mx-auto w-full max-w-[1080px] pb-8 pt-4">
                                        <h2 className="mb-8 flex items-center justify-center gap-6 text-2xl font-semibold text-white/85 before:h-px before:flex-1 before:bg-white/25 after:h-px after:flex-1 after:bg-white/25">
                                            {transI18n("selectPartToSynthesize")}
                                        </h2>
                                        <div className={`mx-auto grid max-w-[900px] gap-6 ${selectedSet.IsPlanarSuit ? "grid-cols-2 max-w-[520px]" : "grid-cols-2 sm:grid-cols-4"}`}>
                                            {availableParts.map(({ slot, part }) => {
                                                const slotInfo = slotIconMap[slot];
                                                const isSelected = selectedRelicSlot === slot;
                                                return (
                                                    <button
                                                        key={slot}
                                                        type="button"
                                                        onClick={() => selectPart(slot)}
                                                        className="group flex flex-col items-center gap-2 rounded-xl p-2 transition hover:bg-white/10 focus-visible:outline focus-visible:outline-2 focus-visible:outline-amber-200"
                                                    >
                                                        <span className={`flex h-32 w-32 items-center justify-center rounded-full border-2 bg-white/10 p-3 transition ${
                                                            isSelected ? "border-amber-200 shadow-[0_0_18px_rgba(253,230,138,0.42)]" : "border-white/30 group-hover:border-white/70"
                                                        }`}>
                                                            <Image
                                                                src={`${process.env.CDN_URL}/${part.Image.ItemFigureIconPath || part.Image.IconPath}`}
                                                                alt=""
                                                                width={96}
                                                                height={96}
                                                                unoptimized
                                                                className="h-full w-full object-contain"
                                                            />
                                                        </span>
                                                        <span className="text-center text-xl font-semibold text-white/90">
                                                            {slotInfo ? transI18n(slotInfo.key) : getLocaleName(locale, part.Name)}
                                                        </span>
                                                    </button>
                                                );
                                            })}
                                        </div>
                                    </div>
                                </>
                            ) : (
                                <div className="flex flex-1 items-center justify-center text-sm text-white/60">
                                    {transI18n("pleaseSelectASet")}
                                </div>
                            )}
                        </section>
                    </div>
                )}
            </section>
        </main>
    );
}
