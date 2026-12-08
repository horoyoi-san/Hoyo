"use client";

import Image from "next/image";
import { usePathname, useRouter } from "next/navigation";
import { useTranslations } from "next-intl";
import useCurrentDataStore from "@/stores/currentDataStore";
import useDetailDataStore from "@/stores/detailDataStore";
import useLocaleStore from "@/stores/localeStore";
import { getNameChar } from "@/helper";

const detailMenu = [
  { label: "characterInformation", path: "", icon: "/theme/icon/misc/IconAvatarDetail.png" },
  { label: "lightcone", path: "lightcone", icon: "/theme/icon/misc/IconAvatarLightCone.png" },
  { label: "trace", path: "skills-info", icon: "/theme/icon/misc/IconAvatarPaths.png" },
  { label: "relic", path: "relics-info", icon: "/theme/icon/misc/IconAvatarRelic.png" },
  { label: "eidolon", path: "eidolons-info", icon: "/theme/icon/misc/IconAvatarRank.png" },
  { label: "showcaseCard", path: "showcase-card", icon: "/theme/icon/misc/DataIcon.png" },
  { label: "monsterSetting", path: "monster-setting", icon: "/theme/icon/misc/MonsterIcon.webp" },
] as const

export default function PageNavigation() {
  const router = useRouter();
  const pathname = usePathname();
  const transI18n = useTranslations("DataPage");
  const locale = useLocaleStore((state) => state.locale);
  const avatarSelected = useCurrentDataStore((state) => state.avatarSelected);
  const baseType = useDetailDataStore((state) => state.baseType);
  const currentPath = pathname?.replace(/^\//, "") || "";

  const navigate = (path: string) => {
    if (typeof document !== "undefined" && document.activeElement instanceof HTMLElement) {
      document.activeElement.blur();
      document.querySelector("[data-page-scroll]")?.scrollTo({ top: 0, behavior: "instant" });
    }
    router.push(`/${path}`, { scroll: false });
  };

  return (
      <div className="flex h-full w-full flex-col gap-4 px-3 py-4 md:px-1 md:py-6">
      {avatarSelected && (
        <div className="flex min-h-18 items-center gap-4.5 px-6">
          {baseType?.[avatarSelected.BaseType]?.Icon && (
            <Image
              src={`${process.env.CDN_URL}/${baseType[avatarSelected.BaseType].Icon}`}
              alt=""
              width={32}
              height={32}
              unoptimized
              className="h-12 w-12 shrink-0 rounded-full object-cover"
            />
          )}
          <div className="min-w-0">
            <p className="text-lg font-semibold tracking-wide text-primary md:text-xl">
              {transI18n(currentPath === "lightcone-picker" ? "lightconePicker" : currentPath === "lightcone" ? "lightcone" : currentPath === "monster-setting" ? "monsterSetting" : "characterInformation")}
            </p>
            <p className="truncate text-base font-medium text-base-content/85 md:text-lg">
              {transI18n(avatarSelected.BaseType.toLowerCase())} / {getNameChar(locale, transI18n, avatarSelected)}
            </p>
          </div>
        </div>
      )}
      <nav
        aria-label="Page navigation"
        className="ml-2 mt-2 flex w-[calc(100%-3rem)] flex-col gap-3 md:ml-[136px] md:w-[calc(100%-8rem)] xl:w-[calc(100%-8rem)]"
      >
        {detailMenu.map((item) => {
          const isLightconePage = item.path === "lightcone" && currentPath === "lightcone-picker";
          const isActive = currentPath === item.path || isLightconePage;
          return (
            <button
              key={item.label}
              type="button"
              onClick={() => {
                navigate(item.path);
              }}
              aria-current={isActive ? "page" : undefined}
                  className={`flex w-full items-center gap-3 rounded-xl px-3 py-2 text-left text-base font-semibold transition-colors md:text-lg ${
                isActive
                  ? "bg-transparent text-primary"
                  : "bg-transparent text-base-content/75 hover:bg-base-100/10 hover:text-base-content"
              }`}
            >
              <span className={`grid h-12 w-12 shrink-0 place-items-center rounded-full ${isActive ? "border border-primary/80 bg-primary/10 shadow-[0_0_16px_rgba(255,220,140,0.2)]" : ""}`}>
                <Image src={item.icon} alt="" width={36} height={36} className="h-9 w-9 object-contain" />
              </span>
              <span className="whitespace-nowrap">{transI18n(item.label)}</span>
            </button>
          );
        })}
      </nav>
    </div>
  );
}
