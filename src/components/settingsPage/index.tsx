"use client"

import { useRouter } from "next/navigation"
import Image from "next/image"
import { Languages, Palette, Settings as SettingsIcon, SlidersHorizontal, UserRound } from "lucide-react"
import { useTranslations } from "next-intl"
import useCurrentDataStore from "@/stores/currentDataStore"
import useLocaleStore from "@/stores/localeStore"
import useModelStore from "@/stores/modelStore"
import useUserDataStore from "@/stores/userDataStore"
import { listCurrentLanguage } from "@/constant/constant"
import { getNameChar } from "@/helper"
import { useShallow } from "zustand/react/shallow"

export default function SettingsPage() {
    const router = useRouter()
    const transI18n = useTranslations("DataPage")
    const { locale, setLocale } = useLocaleStore(
        useShallow((state) => ({
            locale: state.locale,
            setLocale: state.setLocale,
        }))
    )
    const { avatarSelected } = useCurrentDataStore(
        useShallow((state) => ({ avatarSelected: state.avatarSelected }))
    )
    const { avatars, setAvatar } = useUserDataStore(
        useShallow((state) => ({
            avatars: state.avatars,
            setAvatar: state.setAvatar,
        }))
    )
    const setIsOpenManageProfiles = useModelStore((state) => state.setIsOpenManageProfiles)

    const userAvatar = avatars[avatarSelected?.ID ?? ""]
    const profiles = userAvatar?.profileList ?? []

    const handleLocaleChange = (nextLocale: string) => {
        setLocale(nextLocale)
        document.cookie = `MYNEXTAPP_LOCALE=${nextLocale}; path=/; max-age=31536000;`
        router.refresh()
    }

    const handleProfileChange = (profileIndex: number) => {
        if (!userAvatar) return
        setAvatar({ ...userAvatar, profileSelect: profileIndex })
    }

    return (
        <div className="settings-page fixed inset-0 z-[90] flex h-dvh flex-col overflow-hidden bg-ambient-mesh text-white">
            <header className="flex h-[104px] shrink-0 items-center border-b border-white/10 bg-slate-950/55 px-8 backdrop-blur-md">
                <div className="flex w-[30%] min-w-64 items-center gap-3">
                    <SettingsIcon className="h-12 w-12 text-amber-200" />
                    <div>
                        <p className="text-base font-semibold text-amber-200">Settings</p>
                        <p className="text-lg font-semibold">General</p>
                    </div>
                </div>
                <nav aria-label="Settings sections" className="flex flex-1 items-center justify-center gap-2">
                    {[
                        { id: "language-settings", label: transI18n("language"), Icon: Languages },
                        { id: "theme-settings", label: transI18n("theme"), Icon: Palette },
                        { id: "profile-settings", label: transI18n("profile"), Icon: UserRound },
                    ].map(({ id, label, Icon }) => (
                        <a
                            key={id}
                            href={`#${id}`}
                            aria-label={label}
                            title={label}
                            className="flex h-[76px] w-[72px] items-center justify-center border-b-2 border-transparent text-white/75 transition hover:border-amber-200 hover:bg-white/5 hover:text-white"
                        >
                            <Icon className="h-8 w-8" />
                        </a>
                    ))}
                </nav>
                <div className="flex w-[30%] min-w-64 justify-end">
                    <button
                        type="button"
                        onClick={() => router.push("/")}
                        aria-label="Back to Detail"
                        title="Back to Detail"
                        className="flex h-12 w-12 items-center justify-center transition-colors hover:bg-white/10"
                    >
                        <Image src="/theme/icon/misc/BtnCloseIcon.webp" alt="" width={38} height={38} className="h-9 w-9 object-contain" />
                    </button>
                </div>
            </header>

            <main className="min-h-0 flex-1 overflow-y-auto px-6 pb-10 pt-6 sm:px-10 lg:px-[5.2vw]">
                <h1 className="mb-3 flex items-end gap-4 text-2xl font-semibold sm:text-3xl">
                    Settings
                    <span className="mb-1 h-px flex-1 bg-white/35" />
                </h1>

                <section id="language-settings" className="flex min-h-[74px] items-center justify-between border-b border-slate-600/40 bg-white/75 text-slate-800">
                    <span className="px-6 text-lg font-semibold sm:text-2xl">{transI18n("language")}</span>
                    <div className="flex min-h-[74px] w-[28%] min-w-60 items-center justify-end bg-white/35 px-6">
                        <select
                            aria-label={transI18n("language")}
                            value={locale}
                            onChange={(event) => handleLocaleChange(event.target.value)}
                            className="select select-ghost select-lg w-full border-0 bg-transparent text-right text-lg font-semibold text-slate-700 focus:outline-none sm:text-2xl"
                        >
                            {Object.entries(listCurrentLanguage).map(([key, value]) => (
                                <option key={key} value={key}>{value.flag} {value.label}</option>
                            ))}
                        </select>
                    </div>
                </section>

                <section id="theme-settings" className="flex min-h-[74px] items-center justify-between border-b border-slate-600/40 bg-white/75 text-slate-800">
                    <span className="px-6 text-lg font-semibold sm:text-2xl">{transI18n("theme")}</span>
                    <div className="flex min-h-[74px] w-[28%] min-w-60 items-center justify-between bg-white/35 px-6">
                        <span className="grid h-9 w-9 shrink-0 grid-cols-2 gap-1 rounded-lg border border-slate-700/15 bg-white p-1.5 shadow-xs">
                            <span className="rounded-full bg-slate-800" />
                            <span className="rounded-full bg-amber-400" />
                            <span className="rounded-full bg-sky-400" />
                            <span className="rounded-full bg-fuchsia-400" />
                        </span>
                        <span className="text-base font-semibold sm:text-xl">Honkai: Star Rail</span>
                        <span className="text-sm font-medium text-amber-700 sm:text-base">Active</span>
                    </div>
                </section>

                <section id="profile-settings" className="flex min-h-[74px] items-center justify-between border-b border-slate-600/40 bg-white/75 text-slate-800">
                    <span className="px-6 text-lg font-semibold sm:text-2xl">{transI18n("character")}</span>
                    <div className="flex min-h-[74px] w-[28%] min-w-60 items-center justify-end bg-white/35 px-6">
                        <span className="truncate text-base font-semibold sm:text-xl">
                            {avatarSelected ? getNameChar(locale, transI18n, avatarSelected) : transI18n("placeholderCharacter")}
                        </span>
                    </div>
                </section>

                <section className="flex min-h-[74px] items-center justify-between border-b border-slate-600/40 bg-white/75 text-slate-800">
                    <span className="px-6 text-lg font-semibold sm:text-2xl">{transI18n("profile")}</span>
                    <div className="flex min-h-[74px] w-[28%] min-w-60 items-center justify-end gap-4 bg-white/35 px-6">
                        <select
                            aria-label={transI18n("profile")}
                            value={userAvatar?.profileSelect ?? 0}
                            onChange={(event) => handleProfileChange(Number(event.target.value))}
                            disabled={!userAvatar || profiles.length === 0}
                            className="select select-ghost select-lg min-w-0 flex-1 border-0 bg-transparent text-right text-lg font-semibold text-slate-700 focus:outline-none sm:text-2xl"
                        >
                            {profiles.map((profile, index) => (
                                <option key={`${profile.profile_name}-${index}`} value={index}>{profile.profile_name}</option>
                            ))}
                            {profiles.length === 0 && <option value={0}>{transI18n("defaultProfile")}</option>}
                        </select>
                        <button
                            type="button"
                            disabled={!avatarSelected}
                            onClick={() => setIsOpenManageProfiles(true)}
                            className="btn btn-sm border-slate-500/40 bg-white/60 text-slate-800 hover:bg-white"
                        >
                            <SlidersHorizontal className="h-4 w-4" />
                            {transI18n("manageProfiles")}
                        </button>
                    </div>
                </section>
            </main>
        </div>
    )
}
