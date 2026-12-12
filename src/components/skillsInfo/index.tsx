"use client"

import { useTranslations } from "next-intl";
import { useMemo, useState } from "react";
import { traceButtonsInfo, traceLink } from "@/constant/traceConstant";
import useUserDataStore from "@/stores/userDataStore";
import useLocaleStore from "@/stores/localeStore";
import Image from "next/image";
import { replaceByParam, getLocaleName } from '@/helper';
import { mappingStats } from "@/constant/constant";
import { toast } from "react-toastify";
import useCurrentDataStore from "@/stores/currentDataStore";
import { StatusAdd } from '@/types/avatarDetail';
import { SkillDescription } from "./skillDescription";
import { useShallow } from "zustand/react/shallow";

const traceImageAspectRatios: Record<string, number> = {
    Elation: 150 / 100,
    Knight: 150 / 100,
    Mage: 150 / 100,
    Memory: 150 / 100,
    Rogue: 150 / 100,
    Shaman: 150 / 100,
    Warlock: 150 / 100,
    Warrior: 150 / 100,
};

export default function SkillsInfo() {
    const transI18n = useTranslations("DataPage")
    const [isDetailOpen, setIsDetailOpen] = useState(false)
    const locale = useLocaleStore((state) => state.locale)
    const { avatarSelected, skillIDSelected, setSkillIDSelected } = useCurrentDataStore(
        useShallow((state) => ({
            avatarSelected: state.avatarSelected,
            skillIDSelected: state.skillIDSelected,
            setSkillIDSelected: state.setSkillIDSelected,
        }))
    )
    const { avatars, setAvatar } = useUserDataStore(
        useShallow((state) => ({
            avatars: state.avatars,
            setAvatar: state.setAvatar,
        }))
    )
    const traceImageAspectRatio = avatarSelected
        ? traceImageAspectRatios[avatarSelected.BaseType] ?? 1
        : 1
    const traceButtons = useMemo(() => {
        if (!avatarSelected) return
        return traceButtonsInfo[avatarSelected.BaseType]
    }, [avatarSelected])

    const avatarData = useMemo(() => {
        if (!avatarSelected) return
        return avatars[avatarSelected?.ID?.toString()]
    }, [avatarSelected, avatars])

    const avatarSkillTree = useMemo(() => {
        if (!avatarSelected || !avatars[avatarSelected?.ID?.toString()]) return {}
        if (avatars[avatarSelected?.ID?.toString()].enhanced) {
            return avatarSelected?.Enhanced?.[avatars[avatarSelected?.ID?.toString()].enhanced.toString()].SkillTrees || {}
        }
        return avatarSelected?.SkillTrees || {}
    }, [avatarSelected, avatars])

    const skillInfo = useMemo(() => {
        if (!avatarSelected || !skillIDSelected) return
        return avatarSkillTree?.[skillIDSelected || ""]?.["1"]
    }, [avatarSelected, avatarSkillTree, skillIDSelected])

    const getTraceBuffDisplay = (status: StatusAdd) => {
        const dataDisplay = mappingStats[status.PropertyType]
        if (!dataDisplay) return ""
        if (dataDisplay.unit === "%") {
            return `${(status.Value * 100).toFixed(1)}${dataDisplay.unit}`
        }
        if (dataDisplay.name === "SPD") {
            return `${status.Value.toFixed(1)}${dataDisplay.unit}`
        }
        return `${status.Value.toFixed(0)}${dataDisplay.unit}`
    }

    const dataLevelUpSkill = useMemo(() => {
        const skillIds: number[] = skillInfo?.LevelUpSkillID || []
        if (!avatarSelected || !avatarData) return undefined
        let result = Object.values(avatarSelected.Skills || {})?.filter((skill) => skillIds.includes(skill.ID))
        if (avatarData.enhanced) {
            result = Object.values(avatarSelected?.Enhanced?.[avatarData.enhanced.toString()]?.Skills || {})?.filter((skill) => skillIds.includes(skill.ID))
        }

        if (result && result.length > 0) {
            return {
                isServant: false,
                data: result,
                servantData: null,
            }
        }
        const resultServant = Object.values(avatarSelected?.Memosprite?.Skills || {})
            ?.filter((skill) => skillIds.includes(skill.ID))

        if (resultServant && resultServant.length > 0) {
            return {
                isServant: true,
                data: resultServant,
                servantData: avatarSelected.Memosprite,
            }
        }
        return undefined
    }, [skillInfo?.LevelUpSkillID, avatarSelected, avatarData])


    const handlerMaxAll = () => {
        if (!avatarData || !avatarSkillTree) {
            toast.error(transI18n("maxAllFailed"))
            return
        }
        const newData = structuredClone(avatarData)
        newData.data.skills = Object.values(avatarSkillTree).reduce((acc, dataPointEntry) => {
            const firstEntry = Object.values(dataPointEntry)[0];
            if (firstEntry) {
                acc[firstEntry.PointID] = firstEntry.MaxLevel;
            }
            return acc;
        }, {} as Record<string, number>)
        toast.success(transI18n("maxAllSuccess"))
        setAvatar(newData)
    }

    const handlerChangeStatusTrace = (status: boolean) => {
        if (!avatarData || !skillInfo) return
        const newData = structuredClone(avatarData)
        newData.data.skills[skillInfo?.PointID] = status ? 1 : 0

        if (!status && traceLink?.[avatarSelected?.BaseType || ""]?.[skillIDSelected || ""]) {
            traceLink[avatarSelected?.BaseType || ""][skillIDSelected || ""].forEach((pointId) => {
                if (avatarSkillTree?.[pointId]?.["1"]) {
                    newData.data.skills[avatarSkillTree?.[pointId]?.["1"].PointID] = 0
                }
            })
        }
        setAvatar(newData)
    }

    return (
        <div className={`w-full space-y-4 transition-[padding] duration-300 ${isDetailOpen ? "lg:pr-[28rem]" : ""}`}>
            <div className="flex flex-col items-center gap-4">
                <div className="flex w-full justify-center">
                    {traceButtons && avatarSelected && (
                        <div className="relative mt-10 aspect-square w-[min(50rem,calc(100dvh_-_10rem))] max-w-full select-none">
                            <div
                                className="absolute left-1/2 top-1/2 select-none"
                                style={{
                                    width: "100%",
                                    aspectRatio: traceImageAspectRatio,
                                    transform: "translate(-50%, -50%)", 
                                }}
                            >
                                    <Image
                                        unoptimized
                                        src={`/icon/${avatarSelected.BaseType.toLowerCase()}.webp`}
                                        alt=""
                                        aria-hidden="true"
                                        width={512}
                                        height={512}
                                        className="pointer-events-none absolute left-1/2 top-1/2 z-0 h-[80%] w-[80%] -translate-x-1/2 -translate-y-1/2 object-contain opacity-[0.07]"
                                    />
                                    <Image
                                        unoptimized
                                        src={avatarSelected?.BaseType === "Priest"
                                            ? "/traces/Priest.svg"
                                            : `/traces/${avatarSelected?.BaseType}.svg`}
                                        alt={transI18n("skillTree")}
                                        width={512}
                                        priority={true}
                                        height={512}
                                        style={{
                                            filter: "none",
                                            transform: "translateY(0%)",
                                        }}
                                        className="pointer-events-none absolute left-1/2 top-1/2 z-0 h-[80%] w-[80%] -translate-x-1/2 -translate-y-1/2 object-contain"
                                    />
                                    {traceButtons.map((btn, index) => {
                                        if (!avatarSelected?.SkillTrees?.[btn.id]) {
                                            return null
                                        }
                                        const isSelected = skillIDSelected === btn.id;
                                        const isLearned = !!avatarData?.data.skills?.[avatarSkillTree?.[btn.id]?.["1"]?.PointID];

                                        const isMajor = btn.size === "big" || btn.size === "memory" || btn.size === "elation";

                                        return (
                                            <div
                                                key={`${btn.id}-${index}`}
                                                id={btn.id}
                                                className={`
                                                    absolute rounded-full border cursor-pointer transition-all duration-150 ease-out flex justify-center items-center select-none overflow-visible
                                                    ${btn.size === "small" ? "aspect-square w-[5%] border-black/70 bg-white" : ""}
                                                    ${btn.size === "medium" ? "aspect-square w-[8.3%] border-black/70 bg-white" : ""}
                                                    ${btn.size === "big" ? "aspect-square w-[8%] border-[#9c8960]/90 bg-[#302d29]/95 shadow-[inset_0_0_0_2px_rgba(181,158,110,0.22),0_2px_5px_rgba(0,0,0,0.5)]" : ""}
                                                    ${btn.size === "special" ? "aspect-square w-[8%] border-black/70 bg-white" : ""}
                                                    ${btn.size === "memory" ? "aspect-square w-[8%] border-[#9c8960]/90 bg-[#302d29]/95 shadow-[inset_0_0_0_2px_rgba(181,158,110,0.22),0_2px_5px_rgba(0,0,0,0.5)]" : ""}
                                                    ${btn.size === "elation" ? "aspect-square w-[8%] border-[#9c8960]/90 bg-[#302d29]/95 shadow-[inset_0_0_0_2px_rgba(181,158,110,0.22),0_2px_5px_rgba(0,0,0,0.5)]" : ""}
                                                    ${isSelected ? "ring-3 ring-cyan-400 ring-offset-2 ring-offset-base-100 shadow-[0_0_12px_rgba(34,211,238,0.8)] z-20" : "hover:ring-2 hover:ring-primary/40 z-10"}
                                                    ${!isLearned ? "opacity-40 grayscale" : isMajor ? "shadow-[0_0_4px_rgba(183,158,105,0.18)]" : "shadow-[0_0_6px_rgba(255,255,255,0.4)]"}
                                                `}
                                                onClick={() => {
                                                    const nextSkillID = btn.id === skillIDSelected ? null : btn.id
                                                    setSkillIDSelected(nextSkillID)
                                                    setIsDetailOpen(Boolean(nextSkillID))
                                                }}
                                                style={{
                                                    left: btn.left,
                                                    top: btn.top,
                                                    transform: "translate(-50%, -50%)",
                                                }}
                                            >
                                                <Image
                                                    src={`${process.env.CDN_URL}/${avatarSelected?.SkillTrees?.[btn.id]?.["1"]?.Icon}`}
                                                    alt={btn.id.replaceAll("Point", "")}
                                                    priority={true}
                                                    unoptimized
                                                    width={124}
                                                    height={124}
                                                    style={{
                                                        objectFit: "contain",
                                                        padding: "2px",
                                                        filter: btn.size === "big"
                                                            ? "brightness(0) saturate(100%) invert(82%) sepia(17%) saturate(612%) hue-rotate(5deg) brightness(92%) contrast(88%)"
                                                            : !isMajor ? "brightness(0%)" : ""
                                                    }}
                                                />

                                                {btn.size === "special" && (
                                                    <div
                                                        className="absolute inset-0 rounded-full pointer-events-none"
                                                        style={{
                                                            backgroundColor: "#4a6eff",
                                                            mixBlendMode: "screen",
                                                            opacity: 0.8,
                                                        }}
                                                    />
                                                )}
                                                {btn.size === "memory" && (
                                                    <div
                                                        className="absolute inset-0 rounded-full pointer-events-none"
                                                        style={{
                                                            backgroundColor: "#9a89ff",
                                                            mixBlendMode: "screen",
                                                            opacity: 0.12,
                                                        }}
                                                    />
                                                )}
                                                {btn.size === "elation" && (
                                                    <div
                                                        className="absolute inset-0 rounded-full pointer-events-none"
                                                        style={{
                                                            backgroundColor: "#000000",
                                                            mixBlendMode: "screen",
                                                            opacity: 0.15,
                                                        }}
                                                    />
                                                )}
                                                {btn.size === "big" && (
                                                    <div
                                                        className="absolute inset-0 rounded-full pointer-events-none"
                                                        style={{
                                                            backgroundColor: "#030303",
                                                            mixBlendMode: "screen",
                                                            opacity: 0.08,
                                                        }}
                                                    />
                                                )}

                                                {isMajor && (
                                                    <p className="z-12 text-[9px] sm:text-[10px] md:text-xs font-mono font-bold text-center rounded-full absolute -bottom-1.5 bg-black/85 text-white px-1.5 py-0.2 border border-white/20 left-1/2 -translate-x-1/2 shadow-xs whitespace-nowrap pointer-events-none">
                                                        {`${avatarData?.data.skills?.[avatarSkillTree?.[btn.id]?.["1"]?.PointID] || 0}/${avatarSkillTree?.[btn.id]?.["1"]?.MaxLevel}`}
                                                    </p>
                                                )}
                                            </div>
                                        )
                                    })}
                            </div>
                        </div>
                    )}
                </div>

                <div className="-mt-8 flex w-full max-w-[56rem] justify-end gap-2">
                    <button
                        className="btn btn-sm btn-primary rounded-xl font-bold shadow-xs active-press"
                        onClick={handlerMaxAll}
                    >
                        {transI18n("maxAll")}
                    </button>
                </div>
            </div>

            {isDetailOpen && skillIDSelected && avatarSelected?.SkillTrees && avatarData && (
                <div className="fixed right-10 top-16 bottom-4 z-[80] flex w-[min(28rem,calc(100vw-2rem))] flex-col overflow-hidden bg-transparent px-3 pt-1 pb-2">
                    <div className="mb-2 flex shrink-0 justify-end">
                        <button
                            type="button"
                            className="btn btn-ghost btn-circle btn-sm text-base-content hover:bg-base-content/10"
                            onClick={() => setIsDetailOpen(false)}
                            aria-label={transI18n("skills")}
                            title={transI18n("skills")}
                        >
                            <Image
                                src="/theme/icon/arrow-back-1.png"
                                alt=""
                                width={24}
                                height={24}
                                className="h-6 w-6 object-contain"
                            />
                        </button>
                    </div>
                    <div className="min-h-0 flex-1 space-y-6 overflow-y-auto pr-2">
                        {skillIDSelected && avatarSelected?.SkillTrees && avatarData ? (
                            <div className="space-y-5">
                                {skillInfo?.MaxLevel && skillInfo?.MaxLevel > 1 ? (
                                    <div className="space-y-1.5 pb-2">
                                        <div className="text-base font-bold text-base-content/80">
                                            {transI18n("level")}
                                        </div>
                                        <div className="w-full max-w-sm space-y-1">
                                            <input
                                                type="range"
                                                min={1}
                                                max={skillInfo?.MaxLevel || 1}
                                                value={avatarData?.data.skills?.[skillInfo?.PointID] || 1}
                                                onChange={(e) => {
                                                    const newData = structuredClone(avatarData)
                                                    newData.data.skills[skillInfo?.PointID] = parseInt(e.target.value)
                                                    setAvatar(newData)
                                                }}
                                                className="range range-primary range-xs w-full"
                                                step="1"
                                            />
                                            <div className="flex justify-between px-1 text-sm font-mono text-base-content/60">
                                                {Array.from({ length: skillInfo?.MaxLevel || 1 }, (_, index) => index + 1).map((idx) => (
                                                    <span key={idx}>{idx}</span>
                                                ))}
                                            </div>
                                        </div>
                                    </div>
                                ) : skillInfo?.MaxLevel && skillInfo?.MaxLevel === 1 && traceButtons?.find((btn) => btn.id === skillIDSelected)?.size !== "big" ? (
                                    <div className="flex items-center gap-3 pb-2">
                                        <span className="text-base font-bold text-base-content/80">{transI18n("status")}</span>
                                        <input
                                            type="checkbox"
                                            checked={avatarData?.data.skills?.[skillInfo?.PointID] === 1}
                                            className="toggle toggle-primary toggle-sm"
                                            onChange={(e) => {
                                                if (traceButtons?.find((btn) => btn.id === skillIDSelected)?.size === "special") {
                                                    if (e.target.checked) {
                                                        const newData = structuredClone(avatarData)
                                                        newData.data.skills[skillInfo?.PointID] = 1
                                                        setAvatar(newData)
                                                        return
                                                    }
                                                    const newData = structuredClone(avatarData)
                                                    delete newData.data.skills[skillInfo?.PointID]
                                                    setAvatar(newData)
                                                    return
                                                }
                                                handlerChangeStatusTrace(e.target.checked)
                                            }}
                                        />
                                        <span className={`text-sm font-bold ${avatarData?.data.skills?.[skillInfo?.PointID] === 1 ? 'text-primary' : 'text-base-content/40'}`}>
                                            {avatarData?.data.skills?.[skillInfo?.PointID] === 1 ? transI18n("active") : transI18n("inactive")}
                                        </span>
                                    </div>
                                ) : null}

                                {((skillInfo?.PointName && skillInfo?.PointDesc) ||
                                    (skillInfo?.PointName && skillInfo?.StatusAddList.length > 0)) && (
                                    <div className="space-y-1.5">
                                        <h3 className="text-2xl font-extrabold text-base-content">
                                            {getLocaleName(locale, skillInfo.PointName)}
                                        </h3>
                                        {skillInfo.StatusAddList.length > 0 && (
                                            <div className="flex flex-wrap gap-1.5">
                                                {skillInfo.StatusAddList.map((status, index) => (
                                                    <span key={index} className="text-sm font-mono font-bold px-2.5 py-1 rounded-lg bg-primary/10 text-primary border border-primary/20">
                                                        +{getTraceBuffDisplay(status)}
                                                    </span>
                                                ))}
                                            </div>
                                        )}
                                    </div>
                                )}

                                {skillInfo?.PointDesc && (
                                    <div
                                        className="text-base leading-[1.5] text-base-content/90"
                                        dangerouslySetInnerHTML={{
                                            __html: replaceByParam(
                                                getLocaleName(locale, skillInfo?.PointDesc) || "",
                                                skillInfo?.Param || []
                                            )
                                        }}
                                    />
                                )}

                                {skillInfo?.LevelUpSkillID && skillInfo?.LevelUpSkillID.length > 0 && dataLevelUpSkill && (
                                    <div className="space-y-6 pt-1">
                                        {dataLevelUpSkill?.data?.map((skill, index) => (
                                            <div key={index} className={index > 0 ? "border-t border-base-content/10 pt-4" : ""}>
                                                <SkillDescription
                                                    skill={skill}
                                                    locale={locale}
                                                    avatarData={avatarData}
                                                    skillInfo={skillInfo}
                                                    attackTypeLabel={transI18n(dataLevelUpSkill.isServant ? (skill?.AttackType ? "severaltalent" : "servantskill") : (skill?.AttackType ? skill?.AttackType.toLowerCase() : "talent"))}
                                                    skillEffectLabel={skill?.SkillEffect ? transI18n(skill.SkillEffect.toLowerCase()) : undefined}
                                                    isTalent={!dataLevelUpSkill.isServant && (!skill?.AttackType || skill.AttackType.toLowerCase() === "talent")}
                                                />
                                            </div>
                                        ))}
                                    </div>
                                )}
                            </div>
                        ) : (
                            <div className="text-center py-16 text-base-content/40 text-sm italic">
                                {transI18n("selectTraceNodePrompt")}
                            </div>
                        )}
                    </div>
                </div>
            )}
        </div>
    );
}
