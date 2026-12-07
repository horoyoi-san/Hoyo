"use client"

import Image from "next/image"
import { createPortal } from "react-dom"
import { useState } from "react"
import { getLocaleName, replaceByParam } from "@/helper"
import type { SkillDetail } from "@/types"
import { useTranslations } from "next-intl"

type Props = {
    skills: SkillDetail[]
    skillLevels: Record<string, number>
    locale: string
    ultimateCost: number | null
    pathIcon?: string
}

type SkillSlot = "basic" | "talent" | "ultimate" | "skill" | "technique"
type PositionedSkill = {
    skill: SkillDetail
    level: number
    slot: SkillSlot | null
}
type TooltipState = {
    skill: SkillDetail
    level: number
    left: number
    top: number
}

const slotPosition: Record<SkillSlot, { column: number; row: number }> = {
    basic: { column: 1, row: 1 },
    talent: { column: 3, row: 1 },
    ultimate: { column: 2, row: 2 },
    skill: { column: 1, row: 3 },
    technique: { column: 3, row: 3 },
}

function getSkillSlot(skill: SkillDetail): SkillSlot | null {
    switch (skill.AttackType) {
        case "Normal":
            return "basic"
        case "Ultra":
            return "ultimate"
        case "BPSkill":
            return "skill"
        case "Maze":
            return "technique"
        case "Unknown":
            return skill.TypeDesc.en?.toLowerCase() === "talent" ? "talent" : null
        default:
            return null
    }
}

export default function AbilityGrid({ skills, skillLevels, locale, ultimateCost, pathIcon }: Props) {
    const transI18n = useTranslations("DataPage")
    const [activeTooltip, setActiveTooltip] = useState<TooltipState | null>(null)

    const skillsBySlot = new Map<SkillSlot, PositionedSkill>()
    for (const skill of skills) {
        if (skill.AttackType === "MazeNormal" || skill.TypeDesc.en?.toLowerCase() === "innate trace") continue

        const level = Math.max(1, ...skill.RatedSkillTreeID.map((pointId) => skillLevels[String(pointId)] ?? 0))
        const slot = getSkillSlot(skill)
        if (slot && !skillsBySlot.has(slot)) skillsBySlot.set(slot, { skill, level, slot })
    }
    const visibleSkills = [...skillsBySlot.values()]

    const openTooltip = (skill: SkillDetail, level: number) => {
        const width = Math.min(480, window.innerWidth - 24)
        const height = Math.min(840, window.innerHeight - 24)
        const left = window.innerWidth >= 768
            ? Math.max(12, Math.min(window.innerWidth * 0.51, window.innerWidth - width - 12))
            : 12
        const top = Math.max(
            12,
            Math.min(window.innerHeight * 0.11, window.innerHeight - height - 12)
        )
        setActiveTooltip({ skill, level, left, top })
    }

    const renderSkillButton = ({ skill, level, slot }: PositionedSkill) => {
        const skillName = getLocaleName(locale, skill.Name)
        const position = slot ? slotPosition[slot] : undefined
        const button = (
            <button
                key={skill.ID}
                type="button"
                aria-label={`${getLocaleName(locale, skill.TypeDesc)}: ${skillName}`}
                aria-expanded={activeTooltip?.skill.ID === skill.ID}
                onMouseEnter={() => openTooltip(skill, level)}
                onMouseLeave={() => setActiveTooltip(null)}
                onFocus={() => openTooltip(skill, level)}
                onBlur={() => setActiveTooltip(null)}
                onClick={() => openTooltip(skill, level)}
                className="flex min-w-0 flex-col items-center gap-1.5 rounded-lg px-1.5 py-1 text-center text-base font-semibold leading-tight text-base-content drop-shadow-[0_1px_2px_rgba(0,0,0,0.9)] transition hover:bg-base-100/10 focus-visible:outline-2 focus-visible:outline-primary"
                style={position ? { gridColumn: position.column, gridRow: position.row } : undefined}
            >
                <span className="flex h-16 w-16 items-center justify-center rounded-full border border-amber-200/60 bg-[#131720]/90 p-1.5 shadow-[0_0_16px_rgba(242,190,103,0.25)]">
                    <Image
                        src={`${process.env.CDN_URL}/${skill.Icon}`}
                        alt=""
                        width={60}
                        height={60}
                        unoptimized
                        className="h-full w-full rounded-full object-contain"
                    />
                </span>
                <span className="max-w-28">{getLocaleName(locale, skill.TypeDesc) || skillName}</span>
            </button>
        )

        return button
    }

    const activeSkill = activeTooltip?.skill
    const activeDescription = activeSkill
        ? getLocaleName(locale, activeSkill.Desc) || getLocaleName(locale, activeSkill.SimpleDesc)
        : ""
    const activeParams = activeSkill?.Level[String(activeTooltip?.level ?? 1)]?.Param ?? activeSkill?.Level["1"]?.Param ?? []

    return (
        <>
            <div className="relative mx-auto grid min-h-[310px] w-full max-w-[23rem] grid-cols-3 grid-rows-3 items-center justify-items-center gap-x-3 gap-y-3">
                {pathIcon && (
                    <Image
                        src={`${process.env.CDN_URL}/${pathIcon}`}
                        alt=""
                        width={160}
                        height={160}
                        unoptimized
                        aria-hidden="true"
                        className="pointer-events-none absolute left-1/2 top-1/2 h-48 w-48 -translate-x-1/2 -translate-y-1/2 object-contain opacity-[0.1]"
                    />
                )}
                {visibleSkills.filter((item) => item.slot).map(renderSkillButton)}
            </div>
            {visibleSkills.some((item) => !item.slot) && (
                <div className="mt-2 flex flex-wrap justify-center gap-3">
                    {visibleSkills.filter((item) => !item.slot).map(renderSkillButton)}
                </div>
            )}
            {activeTooltip && activeSkill && typeof document !== "undefined" && createPortal(
                <div
                    role="tooltip"
                    className="pointer-events-none fixed z-[10000] max-h-[min(80vh,52.5rem)] w-[min(30rem,calc(100vw-1.5rem))] overflow-y-auto rounded-[1.35rem] border border-white/20 bg-gradient-to-br from-[#22222a] via-[#15161c] to-[#0c0d12] text-white shadow-[0_0_0_1px_rgba(255,255,255,0.06),8px_8px_0_-1px_rgba(7,9,16,0.72),9px_9px_0_0_rgba(220,225,245,0.28),0_24px_64px_rgba(0,0,0,0.68),inset_0_1px_0_rgba(255,255,255,0.16)] backdrop-blur-md"
                    style={{ left: activeTooltip.left, top: activeTooltip.top }}
                >
                    <div className="px-4 pt-3">
                        <span className="inline-flex rounded-sm bg-purple-700/80 px-3 py-1 text-sm font-bold">
                            {getLocaleName(locale, activeSkill.TypeDesc)}
                        </span>
                        <div className="mt-2 flex items-start justify-between gap-3">
                            <h3 className="text-xl font-bold leading-tight">{getLocaleName(locale, activeSkill.Name)}</h3>
                            <span className="shrink-0 text-base text-white/70">Lv. {activeTooltip.level}</span>
                        </div>
                        {getLocaleName(locale, activeSkill.Tag) && (
                            <p className="text-base text-amber-300">[{getLocaleName(locale, activeSkill.Tag)}]</p>
                        )}
                    </div>
                    {(activeSkill.AttackType === "Ultra" && ultimateCost != null || activeSkill.StanceDamageDisplay > 0) && (
                        <div className="mx-5 mt-3 border-y border-white/10 text-base">
                            {activeSkill.AttackType === "Ultra" && ultimateCost != null && (
                                <div className="flex justify-between gap-3 py-1.5">
                                    <span>{transI18n("energyCost")}</span>
                                    <span className="font-mono text-amber-300">{ultimateCost}</span>
                                </div>
                            )}
                            {activeSkill.StanceDamageDisplay > 0 && (
                                <div className="flex justify-between gap-3 py-1.5">
                                    <span>{transI18n("toughnessReduction")}</span>
                                    <span className="font-mono text-amber-300">{activeSkill.StanceDamageDisplay}</span>
                                </div>
                            )}
                        </div>
                    )}
                    <div
                        className="px-5 py-4 text-lg leading-[1.45] text-white/90"
                        dangerouslySetInnerHTML={{ __html: replaceByParam(activeDescription, activeParams) }}
                    />
                </div>,
                document.body
            )}
        </>
    )
}
