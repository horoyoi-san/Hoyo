"use client";

import Image from "next/image";
import { useMemo, useRef, useState } from "react";
import { useRouter } from "next/navigation";
import { useTranslations } from "next-intl";
import { ArrowDownWideNarrow, Copy, Filter, Pencil, Plus, Trash2 } from "lucide-react";
import { calcAffixBonus, calcMainAffixBonus, getLocaleName } from "@/helper";
import { replaceByParam } from "@/helper/replaceByParam";
import { mappingRelicSlot } from "@/constant/constant";
import { mappingStats } from "@/constant/constant";
import useCurrentDataStore from "@/stores/currentDataStore";
import useDetailDataStore from "@/stores/detailDataStore";
import useLocaleStore from "@/stores/localeStore";
import useRelicInventoryStore, {
    isRelicInventorySlot,
    RELIC_INVENTORY_SLOTS,
    type RelicInventoryItem,
    type RelicInventorySlot,
} from "@/stores/relicInventoryStore";
import useUserDataStore from "@/stores/userDataStore";
import useModelStore from "@/stores/modelStore";
import { toast } from "react-toastify";
import { slotIconMap } from "@/components/card/relicCard";
import { useShallow } from "zustand/react/shallow";

function sameRelic(a: RelicInventoryItem, b: RelicInventoryItem) {
    return a.slot === b.slot &&
        a.relic_id === b.relic_id &&
        a.level === b.level &&
        a.main_affix_id === b.main_affix_id &&
        a.sub_affixes.length === b.sub_affixes.length &&
        a.sub_affixes.every((sub, index) => {
            const other = b.sub_affixes[index];
            return other &&
                sub.sub_affix_id === other.sub_affix_id &&
                sub.count === other.count &&
                sub.step === other.step;
        });
}

function toRelicStore(item: RelicInventoryItem) {
    return {
        level: item.level,
        relic_id: item.relic_id,
        relic_set_id: item.relic_set_id,
        main_affix_id: item.main_affix_id,
        sub_affixes: item.sub_affixes.map((sub) => ({ ...sub })),
    };
}

function getRelicRarity(relicId: number) {
    const firstDigit = Number(String(relicId)[0]);
    return firstDigit === 6 ? 5 : firstDigit;
}

type PickerRelicItem = RelicInventoryItem & {
    equippedBy?: { avatarId: string; profileIndex: number };
};

export default function RelicPickerPage() {
    const router = useRouter();
    const transI18n = useTranslations("DataPage");
    const avatarSelected = useCurrentDataStore((state) => state.avatarSelected);
    const locale = useLocaleStore((state) => state.locale);
    const { mapRelicSet, mainAffix, subAffix, mapAvatar, baseType } = useDetailDataStore(
        useShallow((state) => ({
            mapRelicSet: state.mapRelicSet,
            mainAffix: state.mainAffix,
            subAffix: state.subAffix,
            mapAvatar: state.mapAvatar,
            baseType: state.baseType,
        }))
    );
    const { avatars, setAvatar } = useUserDataStore(
        useShallow((state) => ({
            avatars: state.avatars,
            setAvatar: state.setAvatar,
        }))
    );
    const setIsOpenManageProfiles = useModelStore((state) => state.setIsOpenManageProfiles);
    const { relics: storedRelics, addRelic, removeRelic } = useRelicInventoryStore(
        useShallow((state) => ({
            relics: state.relics,
            addRelic: state.addRelic,
            removeRelic: state.removeRelic,
        }))
    );
    const [activeSlot, setActiveSlot] = useState<RelicInventorySlot>(() => {
        if (typeof window === "undefined") return "1";
        const querySlot = new URLSearchParams(window.location.search).get("slot") || "";
        return isRelicInventorySlot(querySlot) ? querySlot : "1";
    });
    const [selectedInstanceId, setSelectedInstanceId] = useState<string | null>(null);
    const [rarityFilter, setRarityFilter] = useState<number | null>(null);
    const [newestFirst, setNewestFirst] = useState(true);
    const [isDeleteConfirmOpen, setIsDeleteConfirmOpen] = useState(false);
    const raritySelectRef = useRef<HTMLSelectElement>(null);

    const userAvatar = avatars[avatarSelected?.ID ?? ""];
    const profileIndex = userAvatar?.profileList?.[userAvatar.profileSelect] ? userAvatar.profileSelect : 0;
    const avatarProfile = userAvatar?.profileList?.[profileIndex];

    const inventoryItems = useMemo<PickerRelicItem[]>(() => {
        const equipped = Object.entries(avatars).flatMap(([avatarId, avatar]) => {
            const selectedProfileIndex = avatar.profileList?.[avatar.profileSelect] ? avatar.profileSelect : 0;
            const profile = avatar.profileList?.[selectedProfileIndex];
            return Object.entries(profile?.relics ?? {}).flatMap(([slot, relic]) => (
                isRelicInventorySlot(slot)
                    ? [{
                        ...relic,
                        slot,
                        instanceId: `equipped-${avatarId}-${selectedProfileIndex}-${slot}-${relic.relic_id}`,
                        equippedBy: { avatarId, profileIndex: selectedProfileIndex },
                    }]
                    : []
            ));
        });
        return [...equipped, ...storedRelics];
    }, [avatars, storedRelics]);

    const visibleItems = useMemo(() => {
        return inventoryItems
            .filter((item) => item.slot === activeSlot)
            .filter((item) => {
                const part = mapRelicSet[String(item.relic_set_id)]?.Parts?.[mappingRelicSlot[item.slot]];
                return part && (!rarityFilter || getRelicRarity(item.relic_id) === rarityFilter);
            })
            .sort((a, b) => newestFirst
                ? b.instanceId.localeCompare(a.instanceId)
                : a.instanceId.localeCompare(b.instanceId));
    }, [activeSlot, inventoryItems, mapRelicSet, newestFirst, rarityFilter]);

    const selectedItem = visibleItems.find((item) => item.instanceId === selectedInstanceId) ?? visibleItems[0];
    const selectedSet = selectedItem ? mapRelicSet[String(selectedItem.relic_set_id)] : undefined;
    const selectedPart = selectedSet?.Parts?.[mappingRelicSlot[selectedItem?.slot ?? activeSlot]];
    const mainAffixData = selectedItem
        ? mainAffix[`5${selectedItem.slot}`]?.[String(selectedItem.main_affix_id)]
        : undefined;
    const mainStatMeta = mainAffixData ? mappingStats[mainAffixData.Property] : undefined;
    const statRows = useMemo(() => {
        if (!selectedItem) return [];
        const rows: { name: string; value: string; icon: string }[] = [];
        if (mainAffixData && mainStatMeta) {
            rows.push({
                name: `${mainStatMeta.name}${mainStatMeta.unit}`,
                value: calcMainAffixBonus(mainAffixData, selectedItem.level),
                icon: mainStatMeta.icon,
            });
        }
        for (const sub of selectedItem.sub_affixes) {
            const affix = subAffix["5"]?.[String(sub.sub_affix_id)];
            const meta = affix ? mappingStats[affix.Property] : undefined;
            if (!affix || !meta) continue;
            rows.push({
                name: `${meta.name}${meta.unit}`,
                value: calcAffixBonus(affix, sub.step, sub.count),
                icon: meta.icon,
            });
        }
        return rows;
    }, [mainAffixData, mainStatMeta, selectedItem, subAffix]);

    const setCount = useMemo(() => {
        if (!selectedItem) return 0;
        const remainingPieces = Object.entries(avatarProfile?.relics ?? {}).filter(
            ([slot, relic]) => slot !== activeSlot && relic.relic_set_id === selectedItem.relic_set_id
        ).length;
        return remainingPieces + 1;
    }, [activeSlot, avatarProfile, selectedItem]);

    const copySelectedRelic = () => {
        if (!selectedItem) return;
        const instanceId = addRelic(activeSlot, toRelicStore(selectedItem));
        setSelectedInstanceId(instanceId);
        toast.success(transI18n("copied"));
    };

    const editSelectedRelic = () => {
        if (!selectedItem) return;
        const instanceId = storedRelics.some((item) => item.instanceId === selectedItem.instanceId)
            ? selectedItem.instanceId
            : addRelic(activeSlot, toRelicStore(selectedItem));
        router.push(`/relic-maker?slot=${activeSlot}&edit=${encodeURIComponent(instanceId)}`, { scroll: false });
    };

    const deleteSelectedRelic = () => {
        if (!selectedItem) return;

        if (storedRelics.some((item) => item.instanceId === selectedItem.instanceId)) {
            removeRelic(selectedItem.instanceId);
        } else if ((selectedItem as PickerRelicItem).equippedBy) {
            const { avatarId, profileIndex: equippedProfileIndex } = (selectedItem as PickerRelicItem).equippedBy!;
            const equippedAvatar = avatars[avatarId];
            const equippedProfile = equippedAvatar?.profileList?.[equippedProfileIndex];
            if (equippedAvatar && equippedProfile) {
                const profileList = [...equippedAvatar.profileList];
                const relics = { ...equippedProfile.relics };
                delete relics[activeSlot];
                profileList[equippedProfileIndex] = { ...equippedProfile, relics };
                setAvatar({ ...equippedAvatar, profileList });
            }
        }

        setSelectedInstanceId(null);
        setIsDeleteConfirmOpen(false);
        toast.success(transI18n("relicDeletedSuccessfully"));
    };

    const equipSelectedRelic = () => {
        if (!selectedItem || !avatarSelected || !userAvatar || !avatarProfile || selectedItem.slot !== activeSlot) return;
        const source = selectedItem as PickerRelicItem;
        const previous = avatarProfile.relics?.[activeSlot];
        const isCurrentItem = previous && sameRelic(
            { ...previous, slot: activeSlot, instanceId: "current" },
            selectedItem
        ) && (!source.equippedBy || (
            source.equippedBy.avatarId === String(avatarSelected.ID) &&
            source.equippedBy.profileIndex === profileIndex
        ));
        if (isCurrentItem) {
            router.push("/relics-info", { scroll: false });
            return;
        }

        if (previous) {
            const oldInventoryItem: RelicInventoryItem = {
                ...previous,
                slot: activeSlot,
                instanceId: `replaced-${avatarSelected?.ID}-${profileIndex}-${activeSlot}-${previous.relic_id}`,
            };
            const alreadyStored = storedRelics.some((item) => sameRelic(item, oldInventoryItem));
            if (!alreadyStored) addRelic(activeSlot, previous);
        }

        if (source.equippedBy && source.equippedBy.avatarId !== String(avatarSelected.ID)) {
            const sourceAvatar = avatars[source.equippedBy.avatarId];
            const sourceProfile = sourceAvatar?.profileList?.[source.equippedBy.profileIndex];
            if (sourceAvatar && sourceProfile) {
                const profileList = [...sourceAvatar.profileList];
                const relics = { ...sourceProfile.relics };
                delete relics[activeSlot];
                profileList[source.equippedBy.profileIndex] = { ...sourceProfile, relics };
                setAvatar({ ...sourceAvatar, profileList });
            }
        }

        const profileList = [...userAvatar.profileList];
        profileList[profileIndex] = {
            ...avatarProfile,
            relics: {
                ...avatarProfile.relics,
                [activeSlot]: {
                    level: selectedItem.level,
                    relic_id: selectedItem.relic_id,
                    relic_set_id: selectedItem.relic_set_id,
                    main_affix_id: selectedItem.main_affix_id,
                    sub_affixes: selectedItem.sub_affixes.map((sub) => ({ ...sub })),
                },
            },
        };
        setAvatar({ ...userAvatar, profileList });
        if (storedRelics.some((item) => item.instanceId === selectedItem.instanceId)) {
            removeRelic(selectedItem.instanceId);
        }
        router.push("/relics-info", { scroll: false });
    };

    const getRelicImage = (item: Pick<RelicInventoryItem, "relic_set_id" | "slot">) =>
        `${process.env.CDN_URL}/spriteoutput/relicfigures/iconrelic_${item.relic_set_id}_${item.slot}.webp`;

    const getWearerIcon = (item: RelicInventoryItem) => {
        const equippedItem = item as PickerRelicItem;
        if (!equippedItem.equippedBy) return null;
        const wearer = mapAvatar[equippedItem.equippedBy.avatarId];
        return wearer?.Image?.AvatarSideIconPath || wearer?.Image?.DefaultAvatarHeadIconPath || null;
    };

    const renderSlotTab = (slot: RelicInventorySlot) => {
        const active = activeSlot === slot;
        const slotInfo = slotIconMap[slot];
        return (
            <button
                key={slot}
                type="button"
                aria-pressed={active}
                title={transI18n(slotInfo.key)}
                onClick={() => {
                    setActiveSlot(slot);
                    setSelectedInstanceId(null);
                    router.replace(`/relic-picker?slot=${slot}`, { scroll: false });
                }}
                className={`relative z-10 flex h-11 ${RELIC_INVENTORY_SLOTS.indexOf(slot) < 4 ? "w-[clamp(56px,4.63vw,76px)]" : "w-[clamp(56px,4.27vw,70px)]"} shrink-0 items-center justify-center border-b-2 transition-colors ${active ? "border-white text-white" : "border-transparent text-white/55 hover:text-white"}`}
            >
                <Image src={slotInfo.icon} alt={transI18n(slotInfo.key)} width={28} height={28} className="h-7 w-7 object-contain brightness-0 invert" />
            </button>
        );
    };

    return (
        <main className="bg-ambient-mesh fixed inset-0 z-[90] overflow-y-auto text-white">
            <header className="absolute left-6 top-4 z-10 flex items-center gap-3 sm:left-10 sm:top-4">
                {avatarSelected && baseType[avatarSelected.BaseType]?.Icon && (
                    <Image
                        src={`${process.env.CDN_URL}/${baseType[avatarSelected.BaseType].Icon}`}
                        alt=""
                        width={36}
                        height={36}
                        unoptimized
                        className="h-9 w-9 shrink-0 object-contain"
                    />
                )}
                <div>
                    <p className="text-sm font-semibold text-amber-300">{transI18n("relicPicker")}</p>
                    <div className="mt-0.5 flex items-center gap-1.5 text-base font-semibold leading-tight">
                        <span>{avatarSelected ? transI18n(avatarSelected.BaseType.toLowerCase()) : ""}</span>
                        {avatarSelected && <span>/</span>}
                        <span>{avatarSelected?.Name ? getLocaleName(locale, avatarSelected.Name) : ""}</span>
                    </div>
                </div>
            </header>

            <button
                type="button"
                aria-label={transI18n("cancel")}
                onClick={() => router.push("/relics-info", { scroll: false })}
                className="absolute right-5 top-3 z-10 flex h-9 w-9 items-center justify-center rounded-full transition-colors hover:bg-white/10 sm:right-8"
            >
                <Image src="/theme/icon/arrow-back-1.png" alt="" width={24} height={24} unoptimized className="h-6 w-6 object-contain" />
            </button>

            <nav aria-label={transI18n("slot")} className="absolute left-6 top-[4.4rem] flex h-11 w-fit max-w-[calc(100vw-3rem)] items-center gap-2 overflow-x-auto sm:left-6 sm:w-[min(28.25rem,30vw)] sm:max-w-none">
                <div className="relative flex h-11 shrink-0">
                    <span aria-hidden="true" className="absolute inset-x-0 bottom-0 h-0.5 bg-white/30" />
                    {RELIC_INVENTORY_SLOTS.slice(0, 4).map(renderSlotTab)}
                </div>
                <div className="relative flex h-11 shrink-0">
                    <span aria-hidden="true" className="absolute inset-x-0 bottom-0 h-0.5 bg-white/30" />
                    {RELIC_INVENTORY_SLOTS.slice(4).map(renderSlotTab)}
                </div>
            </nav>

            <section className={`absolute left-4 right-4 top-[9rem] overflow-y-auto ${selectedItem ? "bottom-[calc(56%+1rem)]" : "bottom-16"} sm:bottom-16 sm:right-auto sm:w-[min(27rem,28vw)] sm:left-[30px]`}>
                {visibleItems.length > 0 ? (
                    <div className="grid grid-cols-4 gap-2">
                        {visibleItems.map((item) => {
                            const part = mapRelicSet[String(item.relic_set_id)]?.Parts?.[mappingRelicSlot[item.slot]];
                            const rarity = getRelicRarity(item.relic_id);
                            const active = selectedItem?.instanceId === item.instanceId;
                            const wearerIcon = getWearerIcon(item);
                            return (
                                <button
                                    key={item.instanceId}
                                    type="button"
                                    aria-pressed={active}
                                    onClick={() => setSelectedInstanceId(item.instanceId)}
                                    className={`group relative flex aspect-[0.86] min-w-0 flex-col items-center overflow-hidden rounded-sm border-b-2 p-1 transition-all ${active ? "z-10 border-white ring-2 ring-white/80" : "border-amber-400/70 hover:brightness-110"}`}
                                >
                                    <Image
                                        src={`/theme/icon/frame/FrameIconRarity${rarity === 5 ? "05" : "04"}.webp`}
                                        alt=""
                                        aria-hidden="true"
                                        fill
                                        unoptimized
                                        className={`pointer-events-none absolute inset-0 z-0 h-full w-full object-fill ${rarity === 3 ? "hue-rotate-[-35deg] saturate-125" : ""}`}
                                    />
                                    <span className="absolute inset-x-1 top-1.5 bottom-6 z-10 flex items-center justify-center overflow-hidden">
                                        <Image
                                            src={getRelicImage(item)}
                                            alt={part ? getLocaleName(locale, part.Name) : ""}
                                            fill
                                            unoptimized
                                            sizes="100px"
                                            className="object-contain p-2 transition-transform group-hover:scale-105"
                                        />
                                    </span>
                                    <span className="absolute inset-x-0 bottom-0 z-10 h-6 bg-black/65" />
                                    <span className="absolute inset-x-1 bottom-[19px] text-center text-[11px] leading-[8px] tracking-normal text-amber-300 drop-shadow-[0_1px_1px_rgba(0,0,0,1)]">{"★".repeat(rarity)}</span>
                                    <span className="absolute inset-x-0 bottom-[3px] text-center text-[16px] font-bold leading-none text-white drop-shadow-[0_1px_2px_rgba(0,0,0,1)]">Lv. {item.level}</span>
                                    {wearerIcon && (
                                        <span className="absolute right-1 top-1 z-20 h-7 w-7 overflow-hidden rounded-full border-2 border-white/90 bg-black shadow-md">
                                            <Image src={`${process.env.CDN_URL}/${wearerIcon}`} alt="" fill unoptimized sizes="28px" className="object-cover" />
                                        </span>
                                    )}
                                </button>
                            );
                        })}
                    </div>
                ) : (
                    <p className="py-12 text-center text-xs text-white/65">{transI18n("noRelicInventory")}</p>
                )}
            </section>

            {selectedItem && selectedSet && selectedPart ? (
                <>
                    <section
                        aria-label={getLocaleName(locale, selectedPart.Name)}
                        className="pointer-events-none absolute inset-y-24 hidden items-center justify-center sm:left-[27rem] sm:right-[22rem] sm:flex"
                    >
                        <div className="relative aspect-square w-[min(34vh,20rem)]">
                            <div className="absolute inset-0 rounded-full border-2 border-white/90 shadow-[0_0_18px_rgba(191,219,254,0.65)]" />
                            <div className="absolute inset-[8%] rounded-full border border-white/20" />
                            <span className="absolute left-[27%] top-[5%] z-10 h-2.5 w-2.5 rounded-full bg-white shadow-[0_0_10px_white]" />
                            <Image
                                src={getRelicImage(selectedItem)}
                                alt=""
                                fill
                                unoptimized
                                sizes="(min-width: 640px) 320px, 60vw"
                                className="object-contain p-8"
                            />
                        </div>
                    </section>

                    <section className="hsr-lightcone-panel absolute bottom-16 left-5 right-5 top-[calc(56%+1rem)] overflow-y-auto text-lg sm:bottom-16 sm:left-auto sm:right-8 sm:top-20 sm:w-[22rem]">
                    <h2 className="text-2xl font-bold leading-tight">{getLocaleName(locale, selectedPart.Name)}</h2>
                    <p className="text-base text-white/70">+{selectedItem.level} · {transI18n(slotIconMap[activeSlot].key)}</p>
                    <div className="mt-2 flex items-center gap-4">
                        <button
                            type="button"
                            aria-label={transI18n("copy")}
                            title={transI18n("copy")}
                            onClick={copySelectedRelic}
                            className="text-white/75 transition-colors hover:text-white"
                        >
                            <Copy className="h-5 w-5" />
                        </button>
                        <button
                            type="button"
                            aria-label={transI18n("relicMaker")}
                            title={transI18n("relicMaker")}
                            onClick={editSelectedRelic}
                            className="text-white/75 transition-colors hover:text-white"
                        >
                            <Pencil className="h-5 w-5" />
                        </button>
                        <button
                            type="button"
                            aria-label={transI18n("deleteRelic")}
                            title={transI18n("deleteRelic")}
                            onClick={() => setIsDeleteConfirmOpen(true)}
                            className="text-rose-400 transition-colors hover:text-rose-300"
                        >
                            <Trash2 className="h-5 w-5" />
                        </button>
                    </div>

                    <div className="mt-2">
                        {statRows.map((stat, index) => (
                            <div key={`${stat.name}-${index}`} className="hsr-side-stat-row grid grid-cols-[20px_minmax(0,1fr)_auto] items-center gap-2">
                                <Image src={`${process.env.CDN_URL}/${stat.icon}`} alt="" width={18} height={18} unoptimized className="h-4.5 w-4.5 object-contain" />
                                <span className="truncate">{stat.name}</span>
                                <span className="font-mono">{stat.value}</span>
                            </div>
                        ))}
                    </div>

                    <div className="mt-2 flex items-center gap-2 text-lg font-semibold text-white/80">
                        <p className="shrink-0">{transI18n("setEffects")}</p>
                        <span aria-hidden="true" className="h-px flex-1 bg-white/35" />
                    </div>
                    <p className="mt-1 text-lg font-bold text-amber-300">{getLocaleName(locale, selectedSet.Name)}</p>
                    <div className="mt-1.5 space-y-2 text-lg leading-[1.4] text-white/90">
                        {Object.entries(selectedSet.Skills).map(([threshold, skill]) => (
                            <p key={threshold}>
                                <span className="font-semibold text-emerald-300">{transI18n("pieceBonus", { count: threshold })}: </span>
                                <span dangerouslySetInnerHTML={{
                                    __html: replaceByParam(getLocaleName(locale, skill.Desc), skill.Param || [])
                                }} />
                                {setCount > 0 && ` (${setCount})`}
                            </p>
                        ))}
                    </div>
                    </section>
                </>
            ) : null}

            <div className="fixed bottom-5 left-5 z-10 flex flex-wrap items-center gap-2 sm:bottom-6 sm:left-10">
                <button
                    type="button"
                    aria-label={transI18n("filter")}
                    title={transI18n("filter")}
                    onClick={() => raritySelectRef.current?.click()}
                    className="flex h-9 w-9 items-center justify-center rounded-full border border-white/80 bg-white/90 text-black shadow-sm"
                >
                    <Filter className="h-4 w-4" />
                </button>
                <select
                    ref={raritySelectRef}
                    aria-label={transI18n("rarity")}
                    value={rarityFilter ?? ""}
                    onChange={(event) => {
                        setRarityFilter(event.target.value ? Number(event.target.value) : null);
                        setSelectedInstanceId(null);
                    }}
                    className="h-9 w-56 rounded-full border border-white/80 bg-white/90 px-4 text-sm font-semibold text-black shadow-sm outline-none"
                >
                    <option value="">{transI18n("rarity")}</option>
                    {[5, 4, 3].map((rarity) => <option key={rarity} value={rarity}>{rarity}★</option>)}
                </select>
                <button
                    type="button"
                    aria-label={newestFirst ? "Newest first" : "Oldest first"}
                    title={newestFirst ? "Newest first" : "Oldest first"}
                    onClick={() => setNewestFirst((current) => !current)}
                    className="flex h-9 w-9 items-center justify-center rounded-full border border-white/80 bg-white/90 text-black shadow-sm"
                >
                    <ArrowDownWideNarrow className="h-4 w-4" />
                </button>
                <button
                    type="button"
                    onClick={() => router.push(`/relic-maker?slot=${activeSlot}`, { scroll: false })}
                    aria-label={transI18n("createNewRelic")}
                    title={transI18n("createNewRelic")}
                    className="flex h-9 w-9 items-center justify-center rounded-full border border-white/80 bg-white/90 text-black shadow-sm transition-colors hover:bg-white"
                >
                    <Plus className="h-5 w-5" />
                </button>
            </div>

            <button
                type="button"
                onClick={() => setIsOpenManageProfiles(true)}
                className="fixed bottom-6 right-[26rem] z-10 h-9 w-28 rounded-full border border-white/80 bg-white/90 text-sm font-semibold text-black shadow-sm transition-colors hover:bg-white"
            >
                {transI18n("loadout")}
            </button>

            <button
                type="button"
                disabled={!selectedItem || !userAvatar || !avatarProfile}
                onClick={equipSelectedRelic}
                className="fixed bottom-6 right-16 z-10 h-9 w-80 rounded-full border border-white/80 bg-white/90 text-sm font-semibold text-black shadow-sm transition-colors hover:bg-white disabled:cursor-not-allowed disabled:opacity-50"
            >
                {transI18n("equipRelic")}
            </button>

            {isDeleteConfirmOpen && selectedItem && (
                <div
                    className="fixed inset-0 z-[130] flex items-center justify-center bg-black/70 p-4 backdrop-blur-sm"
                    role="dialog"
                    aria-modal="true"
                    aria-labelledby="delete-relic-picker-title"
                    onMouseDown={(event) => {
                        if (event.target === event.currentTarget) setIsDeleteConfirmOpen(false);
                    }}
                >
                    <section className="hsr-menu-panel w-full max-w-md overflow-hidden">
                        <header className="flex items-center gap-3 border-b border-black/20 px-5 py-4">
                            <Trash2 className="h-5 w-5 text-[#202630]" />
                            <h2 id="delete-relic-picker-title" className="text-lg font-bold">
                                {transI18n("deleteRelic")}
                            </h2>
                        </header>
                        <div className="px-5 py-5">
                            <p className="text-sm leading-relaxed">
                                {transI18n("deleteRelicConfirm")} {transI18n(slotIconMap[activeSlot].key)}?
                            </p>
                        </div>
                        <footer className="flex justify-end gap-3 border-t border-black/20 bg-black/5 px-5 py-4">
                            <button
                                type="button"
                                onClick={() => setIsDeleteConfirmOpen(false)}
                                className="hsr-menu-button h-10 min-w-24 rounded-full px-5 text-sm font-semibold"
                            >
                                {transI18n("cancel")}
                            </button>
                            <button
                                type="button"
                                onClick={deleteSelectedRelic}
                                className="h-10 min-w-24 rounded-full border border-[#272d37] bg-[#4c5564] px-5 text-sm font-bold text-white hover:bg-[#3b4350]"
                            >
                                {transI18n("confirmDelete")}
                            </button>
                        </footer>
                    </section>
                </div>
            )}
        </main>
    );
}
