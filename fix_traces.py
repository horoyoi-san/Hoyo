"""เติม skills_by_anchor_type ที่ว่างใน freesr-data.json จากข้อมูลใน skills

ใช้: python fix_traces.py   (รันในโฟลเดอร์ที่มี freesr-data.json จะสำรองเป็น .bak ก่อน)
"""
import json
import shutil
from pathlib import Path

# เลขท้าย 3 หลักของรหัส Trace -> anchor
ANCHOR = {1: 1, 2: 2, 3: 3, 4: 4, 7: 5, 101: 6, 102: 7, 103: 8,
          301: 19, 302: 20, 501: 21, 420: 22, 601: 23, 428: 24,
          **{200 + i: 8 + i for i in range(1, 11)}}

path = Path("freesr-data.json")
data = json.loads(path.read_text(encoding="utf-8-sig"))
fixed = []
for avatar_id, avatar in data["avatars"].items():
    info = avatar["data"]
    if info.get("skills_by_anchor_type"):
        continue
    anchors = {
        str(ANCHOR[int(point) % 1000]): level
        for point, level in info["skills"].items()
        if int(point) % 1000 in ANCHOR
    }
    if anchors:
        info["skills_by_anchor_type"] = anchors
        fixed.append(avatar_id)

if fixed:
    shutil.copy(path, "freesr-data.json.bak")
    path.write_text(json.dumps(data, ensure_ascii=False, indent=2), encoding="utf-8")
print("แก้แล้ว:", ", ".join(fixed) or "ไม่มี")
