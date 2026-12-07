"use client"

import { usePathname } from "next/navigation"
import PageNavigation from "@/components/pageNavigation"

export default function PageNavigationRegion() {
  const pathname = usePathname()
  if (pathname === "/settings") return null

  return (
    <aside className="relative z-20 hidden h-full w-[360px] shrink-0 overflow-hidden bg-transparent sm:flex md:w-[400px] xl:w-[420px]">
      <PageNavigation />
    </aside>
  )
}
