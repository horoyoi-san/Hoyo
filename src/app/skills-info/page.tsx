"use client";

import SkillsInfo from "@/components/skillsInfo";
import { NeedAvatarDetail } from "@/components/requireData";

export default function SkillsInfoPage() {
  return (
    <div className="skills-info-page-lock min-h-0 w-full overflow-hidden">
      <NeedAvatarDetail variant="page">
        <SkillsInfo></SkillsInfo>
      </NeedAvatarDetail>
    </div>
  );
}
