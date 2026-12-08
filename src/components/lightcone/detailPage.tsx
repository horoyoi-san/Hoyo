"use client";

import Image from "next/image";
import { LockKeyhole } from "lucide-react";
import { useRouter } from "next/navigation";
import { useTranslations } from "next-intl";
import { useMemo, useRef, useState, type PointerEvent } from "react";
import { mappingStats } from "@/constant/constant";
import { calcPromotion, getLocaleName } from "@/helper";
import { replaceByParam } from "@/helper/replaceByParam";
import useCurrentDataStore from "@/stores/currentDataStore";
import useDetailDataStore from "@/stores/detailDataStore";
import useLocaleStore from "@/stores/localeStore";
import useUserDataStore from "@/stores/userDataStore";
import { useShallow } from "zustand/react/shallow";
import { getLightconeStats } from "./lightconeStats";

const statIcons = {
    ATK: "AttackDelta",
    DEF: "DefenceDelta",
    HP: "HPDelta",
};

export default function LightconeDetailPage() {
    const router = useRouter();
    const transI18n = useTranslations("DataPage");
    const avatarSelected = useCurrentDataStore((state) => state.avatarSelected);
    const { mapLightCone, baseType } = useDetailDataStore(
        useShallow((state) => ({ mapLightCone: state.mapLightCone, baseType: state.baseType }))
    );
    const locale = useLocaleStore((state) => state.locale);
    const { avatars, setAvatar } = useUserDataStore(
        useShallow((state) => ({ avatars: state.avatars, setAvatar: state.setAvatar }))
    );
    const [cardRotation, setCardRotation] = useState({ x: 0, y: 0 });
    const [isDraggingCard, setIsDraggingCard] = useState(false);
    const [isLevelSettingsOpen, setIsLevelSettingsOpen] = useState(false);
    const dragStart = useRef<{
        pointerId: number;
        clientX: number;
        clientY: number;
        rotationX: number;
        rotationY: number;
    } | null>(null);

    const userAvatar = avatars[avatarSelected?.ID ?? ""];
    const profileIndex = userAvatar?.profileList?.[userAvatar.profileSelect] ? userAvatar.profileSelect : 0;
    const avatarProfile = userAvatar?.profileList?.[profileIndex];
    const lightcone = avatarProfile?.lightcone ?? null;
    const detail = lightcone ? mapLightCone[String(lightcone.item_id)] : undefined;
    const stats = useMemo(() => getLightconeStats(detail, lightcone), [detail, lightcone]);
    const statValues = Object.fromEntries(stats.map(({ key, value }) => [key, value])) as Record<string, number>;
    const rankData = detail?.Skills.Level[String(lightcone?.rank ?? 1)];
    const pathName = detail ? transI18n(detail.BaseType.toLowerCase()).replace(/^the\s+/i, "") : "";
    const matchesPath = Boolean(detail && avatarSelected?.BaseType === detail.BaseType);
    const abilityText = detail
        ? replaceByParam(getLocaleName(locale, detail.Skills.Desc), rankData?.Param)
        : "";

    const updateLightcone = (updates: Partial<NonNullable<typeof lightcone>>) => {
        if (!userAvatar || !avatarProfile || !lightcone) return;
        const profileList = [...userAvatar.profileList];
        profileList[profileIndex] = { ...avatarProfile, lightcone: { ...lightcone, ...updates } };
        setAvatar({ ...userAvatar, profileList });
    };

    const handleCardPointerDown = (event: PointerEvent<HTMLDivElement>) => {
        if (event.pointerType === "mouse" && event.button !== 0) return;
        event.preventDefault();
        event.currentTarget.setPointerCapture(event.pointerId);
        dragStart.current = {
            pointerId: event.pointerId,
            clientX: event.clientX,
            clientY: event.clientY,
            rotationX: cardRotation.x,
            rotationY: cardRotation.y,
        };
        setIsDraggingCard(true);
    };

    const handleCardPointerMove = (event: PointerEvent<HTMLDivElement>) => {
        const start = dragStart.current;
        if (!start || start.pointerId !== event.pointerId) return;
        const rotationX = Math.max(-80, Math.min(80, start.rotationX - (event.clientY - start.clientY) * 0.5));
        const rotationY = start.rotationY + (event.clientX - start.clientX) * 0.5;
        setCardRotation({ x: rotationX, y: rotationY });
    };

    const handleCardPointerEnd = (event: PointerEvent<HTMLDivElement>) => {
        if (dragStart.current?.pointerId !== event.pointerId) return;
        if (event.currentTarget.hasPointerCapture(event.pointerId)) {
            event.currentTarget.releasePointerCapture(event.pointerId);
        }
        dragStart.current = null;
        setIsDraggingCard(false);
    };

    const openPicker = () => router.push("/lightcone-picker", { scroll: false });

    return (
        <main className="detail-page-scroll-lock relative mx-auto grid min-h-[520px] w-full grid-cols-1 gap-5 pb-3 lg:h-[calc(100dvh-11rem)] lg:min-h-[500px] lg:grid-cols-[minmax(0,1fr)_21rem] xl:grid-cols-[minmax(0,1fr)_25rem]">
            <section className="relative flex min-h-[360px] items-center justify-center overflow-visible lg:min-h-0">
                <div
                    className={`lightcone-card-stage relative h-[min(68dvh,620px)] w-[min(44dvh,420px)] min-h-[360px] min-w-[250px] max-w-full lg:translate-y-1 lg:h-[min(72dvh,680px)] lg:w-[min(50dvh,480px)] ${isDraggingCard ? "is-dragging" : ""}`}
                    role="group"
                    aria-label={transI18n("lightcone")}
                    tabIndex={0}
                    onPointerDown={handleCardPointerDown}
                    onPointerMove={handleCardPointerMove}
                    onPointerUp={handleCardPointerEnd}
                    onPointerCancel={handleCardPointerEnd}
                    onLostPointerCapture={handleCardPointerEnd}
                    onKeyDown={(event) => {
                        if (event.key === "ArrowLeft") setCardRotation((value) => ({ ...value, y: value.y - 10 }));
                        if (event.key === "ArrowRight") setCardRotation((value) => ({ ...value, y: value.y + 10 }));
                        if (event.key === "ArrowUp") setCardRotation((value) => ({ ...value, x: Math.max(-80, value.x - 10) }));
                        if (event.key === "ArrowDown") setCardRotation((value) => ({ ...value, x: Math.min(80, value.x + 10) }));
                    }}
                >
                    <div
                        className="lightcone-card-model"
                        style={{ transform: `rotateZ(4deg) rotateX(${cardRotation.x}deg) rotateY(${cardRotation.y}deg)` }}
                    >
                        <div className="lightcone-card-frame absolute inset-[4%]">
                            <div className="lightcone-card-art">
                                {detail?.Image?.ImagePath ? (
                                    <Image
                                        src={`${process.env.CDN_URL}/${detail.Image.ImagePath}`}
                                        alt={getLocaleName(locale, detail.Name)}
                                        fill
                                        unoptimized
                                        priority
                                        sizes="480px"
                                        className="object-cover"
                                    />
                                ) : (
                                    <>
                                        <Image
                                            src="/theme/icon/lightcone-frame/LightCore_Empty.webp"
                                            alt=""
                                            fill
                                            unoptimized
                                            className="scale-[0.88] object-contain opacity-20 mix-blend-screen"
                                        />
                                        <span className="absolute inset-0 flex items-center justify-center text-4xl font-light text-white/75">+</span>
                                    </>
                                )}
                            </div>
                            {!detail && (
                                <Image
                                    src="/theme/icon/lightcone-frame/FrameLightConeEmpty.webp"
                                    alt=""
                                    fill
                                    unoptimized
                                    className="pointer-events-none z-20 object-fill opacity-75"
                                />
                            )}
                        </div>
                    </div>
                </div>
            </section>

            <aside className="hsr-lightcone-panel relative flex min-w-0 flex-col gap-1 pb-20 pt-3 text-lg lg:absolute lg:right-0 lg:top-0 lg:bottom-0 lg:z-20 lg:w-[21rem] xl:w-[25rem]">
                <div className="flex items-center justify-between gap-3">
                    <h1 className="min-w-0 truncate text-3xl font-bold leading-tight">
                        {detail ? getLocaleName(locale, detail.Name) : transI18n("noLightconeEquipped")}
                    </h1>
                    {detail && <LockKeyhole aria-hidden="true" className="h-6 w-6 shrink-0 text-white/85" />}
                </div>
                {detail && baseType[detail.BaseType] && (
                    <div className="hsr-character-path flex items-center gap-2 rounded-sm px-2.5 py-1 text-xl">
                        <Image
                            src={`${process.env.CDN_URL}/${baseType[detail.BaseType].Icon}`}
                            alt=""
                            width={24}
                            height={24}
                            unoptimized
                            className="h-6 w-6 object-contain"
                        />
                        <span>{transI18n(detail.BaseType.toLowerCase())}</span>
                    </div>
                )}

                <div className="flex h-6 items-center gap-2.5" role="img" aria-label="Light Cone promotion level: 6 steps">
                    {Array.from({ length: 6 }, (_, index) => (
                        <Image
                            key={index}
                            src="/theme/icon/misc/PromotionLvStepFrame.webp"
                            alt=""
                            width={15}
                            height={22}
                            unoptimized
                            className="h-[22px] w-[15px] object-fill"
                            style={{ filter: "brightness(0) saturate(100%) invert(86%) sepia(30%) saturate(520%) hue-rotate(2deg) brightness(103%) contrast(92%)" }}
                        />
                    ))}
                </div>

                <div className="flex items-center justify-between border-b border-white/35 pb-2 text-2xl text-white/85">
                    <span>Lv. {lightcone?.level ?? 1} /80</span>
                </div>
                {isLevelSettingsOpen ? (
                    lightcone && (
                        <section className="mt-2 flex flex-col gap-3 rounded-lg border border-white/15 bg-white/5 p-3">
                            <h2 className="text-sm font-bold">{transI18n("lightconeSettings")}</h2>
                            <div className="space-y-1 border-t border-white/10 pt-3">
                                <div className="flex items-center justify-between text-xs font-semibold">
                                    <span>{transI18n("level")}</span>
                                    <span className="font-mono text-primary">Lv. {lightcone.level} / 80</span>
                                </div>
                                <input
                                    type="range"
                                    min="1"
                                    max="80"
                                    value={lightcone.level}
                                    aria-label={transI18n("level")}
                                    onChange={(event) => {
                                        const level = Number(event.target.value);
                                        updateLightcone({ level, promotion: calcPromotion(level) });
                                    }}
                                    className="range range-primary range-xs w-full"
                                />
                            </div>
                        </section>
                    )
                ) : (
                    <>
                        <div className="mt-2 text-lg">
                            {[
                                ["HP", transI18n("hp")],
                                ["ATK", transI18n("atk")],
                                ["DEF", transI18n("def")],
                            ].map(([key, label]) => {
                                const icon = mappingStats[statIcons[key as keyof typeof statIcons]]?.icon;
                                return (
                                    <div key={key} className="hsr-side-stat-row flex items-center justify-between gap-2">
                                        <span className="flex min-w-0 items-center gap-2">
                                            {icon && (
                                                <Image
                                                    src={`${process.env.CDN_URL}/${icon}`}
                                                    alt=""
                                                    width={20}
                                                    height={20}
                                                    unoptimized
                                                    className="h-5 w-5 object-contain"
                                                />
                                            )}
                                        <span className="uppercase">{label}</span>
                                        </span>
                                        <span className="font-mono">{Math.round(statValues[key] ?? 0).toLocaleString()}</span>
                                    </div>
                                );
                            })}
                        </div>

                <div className="mt-2 flex items-center gap-3 text-2xl font-semibold text-white/90">
                    <p className="shrink-0">{transI18n("lightconeAbility")}</p>
                    <span aria-hidden="true" className="h-px flex-1 bg-white/35" />
                </div>
                        {detail && lightcone && (
                            <div className="max-h-[min(38vh,24rem)] overflow-y-auto pr-2 text-xl leading-[1.35] text-white/90">
                                <div className="mb-2 grid grid-cols-2 items-end gap-x-3 gap-y-1 text-lg text-white/85">
                                    <div className="flex min-h-10 items-center gap-2 leading-tight">
                                        {baseType[detail.BaseType]?.Icon && (
                                            <Image
                                                src={`${process.env.CDN_URL}/${baseType[detail.BaseType].Icon}`}
                                                alt=""
                                                aria-hidden="true"
                                                width={22}
                                                height={22}
                                                unoptimized
                                                className="h-[22px] w-[22px] shrink-0 object-contain"
                                            />
                                        )}
                                        <span>{locale.startsWith("th") ? `สาย${pathName}` : `The ${pathName} Rank`}</span>
                                    </div>
                                    <label className="flex min-w-0 flex-col gap-1">
                                        <span className="truncate">{transI18n("superimpositionRank").replace(/\s*rank$/i, "")}</span>
                                        <select
                                            aria-label={transI18n("superimpositionRank")}
                                            value={lightcone.rank}
                                            onChange={(event) => updateLightcone({ rank: Number(event.target.value) })}
                                            className="hsr-character-select select select-sm h-8 min-h-0 w-full rounded-md border px-3 py-0 text-base shadow-[0_2px_10px_rgba(0,0,0,0.3)]"
                                        >
                                            {Array.from({ length: Math.min(detail.MaxRank, 5) }, (_, index) => index + 1).map((rank) => (
                                                <option key={rank} value={rank}>S{rank}</option>
                                            ))}
                                        </select>
                                    </label>
                                </div>
                                <p className="mb-1.5 text-xl font-semibold text-white">{getLocaleName(locale, detail.Skills.Name)}</p>
                                <p className={`mb-1.5 text-lg font-semibold ${matchesPath ? "text-emerald-300" : "text-white/75"}`}>
                                    {locale.startsWith("th") ? (
                                        <>เอฟเฟกต์นี้ใช้ได้เฉพาะตัวละครสาย<span className="text-orange-400">{pathName}</span></>
                                    ) : (
                                        <>The following effects only work on characters of the Path of <span className="text-orange-400">{pathName}</span>.</>
                                    )}
                                </p>
                                <div
                                    className={`text-xl leading-[1.35] ${matchesPath ? "text-emerald-300" : "text-white/85"}`}
                                    dangerouslySetInnerHTML={{ __html: abilityText }}
                                />
                            </div>
                        )}
                    </>
                )}

                <div className="absolute bottom-0 right-0 flex w-full items-center gap-2">
                    <button
                        type="button"
                        onClick={openPicker}
                        className="hsr-menu-button btn btn-md h-11 min-h-0 flex-1 rounded-full px-4 text-base font-bold"
                    >
                        {transI18n("equipLightcone")}
                    </button>
                    <button
                        type="button"
                        aria-label={transI18n("lightconeSettings")}
                        aria-pressed={isLevelSettingsOpen}
                        title={transI18n("lightconeSettings")}
                        disabled={!lightcone}
                        onClick={() => setIsLevelSettingsOpen((show) => !show)}
                        className="hsr-menu-button btn btn-md h-11 min-h-0 flex-1 rounded-full px-4 text-base font-bold disabled:opacity-40"
                    >
                        {transI18n("level")}
                    </button>
                </div>
            </aside>
        </main>
    );
}
