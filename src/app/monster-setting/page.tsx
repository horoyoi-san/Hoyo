"use client";

import dynamic from "next/dynamic";
import { useTranslations } from "next-intl";
import ModalLoading from "@/components/modalLoading";

const MonsterBar = dynamic(() => import("@/components/monsterBar"), {
    ssr: false,
    loading: () => <ModalLoading message="Loading Monster Data..." />,
});

export default function MonsterSettingPage() {
    const transI18n = useTranslations("DataPage");

    return (
        <div className="flex min-h-full w-full flex-col gap-4 pb-6">
            <h1 className="border-b border-base-content/15 pb-3 text-2xl font-bold tracking-tight text-base-content">
                {transI18n("monsterSetting")}
            </h1>
            <MonsterBar />
        </div>
    );
}
