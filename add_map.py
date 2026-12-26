#!/usr/bin/env python3
"""add_map.py - ดึงแมพจาก LevelOutput ใส่ลง res.json

python add_map.py              เติมทุกแมพที่ยังขาด
python add_map.py 1060101      สร้าง ID ที่ระบุใหม่ (entrance หรือ floor)
python add_map.py 1060101 all  เอา group ฝั่ง client ด้วย
ต้องมีในโฟลเดอร์เดียวกัน: res.json, MapEntrance.json, MazePlane.json, LevelOutput.zip (หรือโฟลเดอร์ LevelOutput)
AvatarConfig.json
MazeBuff.json
AvatarMazeBuff.json หรือไฟล์ที่เกี่ยวกับเทคนิคตัวละคร ถ้ามี
RelicSetConfig.json
AvatarRelicRecommend.json
"""
import json, os, shutil, sys, zipfile

STATE = {'': 0, 'CheckPointEnable': 8, 'Locked': 2, 'EventClose': 18, 'Open': 1, 'CheckPointDisable': 8, 'ChestClosed': 12, 'CustomState01': 101, 'ChestLocked': 11, 'Hidden': 20, 'BridgeState1': 3, 'TeleportGate0': 21, 'TriggerDisable': 9, 'Elevator1': 14, 'CustomState02': 102, 'CustomState04': 104, 'TriggerEnable': 10, 'Elevator2': 15, 'CustomState03': 103, 'CustomState05': 105, 'EventOpen': 18, 'BridgeState3': 5, 'BridgeState2': 4, 'BridgeState4': 6}
STATE_BY_PROP = {'2004|': 8, '102195|': 8, '103030|Locked': 1, '103030|': 1, '100075|Open': 0, '100078|Open': 2, '100088|': 1, '1025|': 8, '1032|': 8, '104038|Open': 0, '104039|Open': 0, '104017|Locked': 1, '104004|Open': 0, '104006|': 1, '104090|Open': 0, '104157|': 1, '105000|Open': 0, '100001|': 1, '300003|': 1, '100003|': 1, '100021|': 1, '100005|': 1, '101019|': 1, '101070|Open': 8, '102001|': 1, '102000|Open': 0, '102079|Open': 0, '217|Open': 0, '102002|': 1, '102103|Elevator2': 2, '102109|Locked': 1, '102233|Open': 0, '102234|': 1, '103039|Open': 0, '103031|': 1, '103033|Open': 0, '103031|Locked': 1, '103032|': 1, '103076|Open': 0, '103077|Open': 0, '103044|Open': 0, '103008|Open': 0, '103141|Open': 0, '103188|Open': 0, '103029|': 1, '104017|': 1, '104019|Open': 0, '104236|': 1, '104105|': 1, '104218|Locked': 1, '104005|': 1, '104218|': 1, '104359|': 1, '104399|CustomState01': 104, '105001|': 1, '105003|': 1, '105033|Open': 0, '105098|Locked': 0, '105002|': 1, '105021|': 1, '105068|': 1, '105338|Locked': 1, '105020|': 1, '100001|Locked': 1, '300003|Locked': 1, '100002|': 1, '103011|': 1, '103034|': 1, '102109|': 1, '104007|': 1, '104259|': 1, '104018|': 1, '2003|': 1, '105140|': 1, '104051|': 1}
PLANE_TYPE = {"Town": 1, "Maze": 2, "Train": 3, "Challenge": 4, "Rogue": 5, "Raid": 6, "AetherDivide": 7, "TrialActivity": 8}

for stream in (sys.stdout, sys.stderr):
    stream.reconfigure(encoding="utf-8", errors="replace")
HERE = os.path.dirname(os.path.abspath(__file__))
path = lambda name: os.path.join(HERE, name)


def load(name):
    with open(path(name), encoding="utf-8-sig") as f:
        return json.load(f)


class LevelOutput:
    def __init__(self):
        self.zip = None
        if os.path.isdir(path("LevelOutput")):
            self.root = path("LevelOutput")
        else:
            self.zip = zipfile.ZipFile(path("LevelOutput.zip"))

    def read(self, rel):
        """คืนค่า None ถ้าไม่มีไฟล์"""
        try:
            if self.zip:
                raw = self.zip.read(rel)
            else:
                with open(os.path.join(self.root, rel), "rb") as f:
                    raw = f.read()
        except (KeyError, FileNotFoundError):
            return None
        return json.loads(raw.decode("utf-8-sig"))


def num(v):
    return int(round(v * 1000))


def transform(o):
    return ({"x": num(o.get("PosX", 0)), "y": num(o.get("PosY", 0)), "z": num(o.get("PosZ", 0))},
            {"x": 0, "y": num(o.get("RotY", 0)), "z": 0})


def usable(items):
    return [i for i in items if not i.get("IsDelete") and not i.get("IsClientOnly")]


def prop_state(p, unknown):
    st = p.get("State", "")
    key = f"{p.get('PropID')}|{st}"
    if key in STATE_BY_PROP:
        return STATE_BY_PROP[key]
    if st not in STATE:
        unknown.add(st)
    return STATE.get(st, 0)


def scene(gid, group, groups, unknown):
    s = {"monsters": [], "npcs": [], "props": [], "teleports": {}, "chests": [],
         "finishedSubMissions": [], "finishedMainMissions": []}
    for m in usable(group.get("MonsterList", [])):
        if m.get("EventID"):
            pos, rot = transform(m)
            s["monsters"].append({"groupId": gid, "instId": m.get("ID", 0), "eventId": m["EventID"],
                                  "pos": pos, "rot": rot, "monsterId": m.get("NPCMonsterID", 0)})
    for n in usable(group.get("NPCList", [])):
        pos, rot = transform(n)
        s["npcs"].append({"groupId": gid, "instId": n.get("ID", 0), "pos": pos, "rot": rot, "npcId": n.get("NPCID", 0)})
    for p in usable(group.get("PropList", [])):
        pos, rot = transform(p)
        s["props"].append({"groupId": gid, "instId": p.get("ID", 0), "propState": prop_state(p, unknown),
                           "pos": pos, "rot": rot, "propId": p.get("PropID", 0)})
        if p.get("ChestID"):
            s["chests"].append(p["ChestID"])
        if p.get("MappingInfoID") and p.get("AnchorID"):
            for a in groups.get(p.get("AnchorGroupID"), {}).get("AnchorList", []):
                if a.get("ID") == p["AnchorID"]:
                    pos, rot = transform(a)
                    s["teleports"][str(p["MappingInfoID"])] = {
                        "anchorId": p["AnchorID"], "groupId": p["AnchorGroupID"],
                        "instId": p.get("ID", 0), "pos": pos, "rot": rot}
    return s


def build(entrance, planes, level, all_groups):
    plane_id, floor_id = entrance["PlaneID"], entrance["FloorID"]
    plane = planes[plane_id]
    floor = level.read(f"RuntimeFloor/P{plane_id}_F{floor_id}.json")
    if floor is None:
        raise ValueError(f"ไม่มีไฟล์ RuntimeFloor ของ floor {floor_id}")

    groups = {}
    for g in floor["GroupInstanceList"]:
        data = level.read(g["GroupPath"].replace("Config/LevelOutput/", ""))
        if data is not None and not g.get("IsDelete"):
            groups[g["ID"]] = data

    unknown = set()
    scenes = {str(i): scene(i, g, groups, unknown) for i, g in groups.items()
              if not g.get("OwnerMainMissionID") and (all_groups or g.get("LoadSide") == "Server")}

    sections = []
    nav = (floor.get("NavmapConfigPath") or "").replace("Config/LevelOutput/", "")
    info = level.read(nav) if nav else None
    if info:
        sections = sorted({s.get("ID", 0) for a in info.get("AreaList", [])
                           for s in a.get("MinimapVolume", {}).get("Sections", [])})

    dimension = (floor.get("DimensionList") or [{}])[0]
    saved = dimension.get("SavedValues") or floor.get("SavedValues") or []

    data = {"scenes": scenes, "isEnteredSceneInfo": True,
            "planeType": PLANE_TYPE[plane["PlaneType"]], "worldId": plane["WorldID"]}
    if entrance.get("StartAnchorID"):
        data["startAnchorId"] = entrance["StartAnchorID"]
        data["startGroupId"] = entrance.get("StartGroupID", 0)
    data["sections"] = sections
    data["savedValues"] = {v["Name"]: v.get("DefaultValue", 0) for v in saved}
    if unknown:
        print(f"  เตือน: ไม่รู้จัก State {sorted(unknown)} ใส่เป็น 0")
    return {f"P{plane_id}_F{plane['StartFloorID']}": data}


def save(res):
    target = path("res.json")
    if not os.path.exists(target + ".bak"):
        shutil.copy2(target, target + ".bak")
    with open(target + ".tmp", "w", encoding="utf-8", newline="\r\n") as f:
        f.write(json.dumps(res, ensure_ascii=False, indent=4))
    os.replace(target + ".tmp", target)


WEAKNESS = {"Physical": 1000111, "Fire": 1000112, "Ice": 1000113, "Thunder": 1000114,
            "Wind": 1000115, "Quantum": 1000116, "Imaginary": 1000117}


def update_avatars(res):
    """เติมตัวละครและ relic ที่ขาด ไม่ลบหรือแก้ค่าเดิม ข้ามส่วนที่ไม่มีไฟล์"""
    changes = 0
    if os.path.exists(path("AvatarConfig.json")) and os.path.exists(path("AvatarDefaultMazeBuff.json")):
        info = {a["AvatarID"]: a for a in load("AvatarConfig.json")}
        added = []
        for row in load("AvatarDefaultMazeBuff.json"):
            key, avatar = str(row["ID"]), info.get(row["ID"])
            if key in res["avatarConfigs"] or not avatar or avatar.get("DamageType") not in WEAKNESS:
                continue
            res["avatarConfigs"][key] = {"weaknessBuffId": WEAKNESS[avatar["DamageType"]],
                                         "techniqueBuffIds": row["DefaultMazeBuffIDList"]}
            added.append(key)
        print(f"ตัวละครที่เพิ่ม {len(added)}: {' '.join(added)}")
        changes += len(added)
    else:
        print("ข้ามตัวละคร (ไม่มี AvatarConfig.json / AvatarDefaultMazeBuff.json)")

    if os.path.exists(path("AvatarRelicRecommend.json")):
        count = 0
        for row in load("AvatarRelicRecommend.json"):
            for relic_set in row.get("Set4IDList", []) + row.get("Set2IDList", []):
                avatars = res["relicAvatarRecommend"].setdefault(str(relic_set), [])
                if row["AvatarID"] not in avatars:
                    avatars.append(row["AvatarID"])
                    count += 1
        print(f"relic แนะนำที่เพิ่ม: {count} รายการ")
        changes += count
    else:
        print("ข้าม relic (ไม่มี AvatarRelicRecommend.json)")
    return changes


def main():
    print("กำลังโหลดไฟล์...")
    res = load("res.json")
    entrances = {e["ID"]: e for e in load("MapEntrance.json")}
    planes = {p["PlaneID"]: p for p in load("MazePlane.json")}
    level = LevelOutput()
    configs, defaults = res["levelOutputConfigs"], res["mapDefaultEntranceMap"]

    args = [a.lower() for a in sys.argv[1:]]
    all_groups = "all" in args
    wanted = [a for a in args if a != "all"]
    if wanted:  # ระบุ ID เอง: สร้างใหม่ทับ
        targets = []
        for word in wanted:
            n = int(word) if word.isdigit() else None
            found = [entrances[n]] if n in entrances else [e for e in entrances.values() if e["FloorID"] == n]
            if not found:
                print(f"{word}: ไม่พบใน MapEntrance.json")
            targets += found
    else:  # ไม่ระบุ: เอาเฉพาะที่ยังไม่มีใน res.json
        targets = [e for i, e in entrances.items() if str(i) not in configs]
        print(f"entrance ที่ยังขาด: {len(targets)}")

    done, failed = 0, 0
    for e in targets:
        key = str(e["ID"])
        try:
            configs[key] = build(e, planes, level, all_groups)
        except Exception as error:
            print(f"{key}: ทำไม่สำเร็จ ({error})")
            failed += 1
            continue
        print(f"ใส่ {key} (floor {e['FloorID']})")
        done += 1

    # เติม default entrance ของ floor ที่ยังไม่มี (ใช้เลขตรงกับ floor ก่อน ไม่มีก็เลขน้อยสุด)
    by_floor = {}
    for i, e in sorted(entrances.items()):
        if str(i) in configs:
            by_floor.setdefault(e["FloorID"], []).append(i)
    filled = 0
    for floor_id, ids in by_floor.items():
        if str(floor_id) not in defaults:
            defaults[str(floor_id)] = floor_id if floor_id in ids else ids[0]
            filled += 1

    extra = update_avatars(res)

    if done or filled or extra:
        save(res)
        print(f"บันทึกแล้ว: ใส่ {done} แมพ, เติม default {filled} floor, ตัวละคร/relic {extra}, ไม่สำเร็จ {failed}")
        print("ต้นฉบับอยู่ที่ res.json.bak | รีสตาร์ท gameserver ด้วย")
    else:
        print(f"ไม่มีอะไรให้บันทึก (ไม่สำเร็จ {failed})")


if __name__ == "__main__":
    try:
        main()
    except FileNotFoundError as error:
        print(f"ไม่พบไฟล์: {error.filename}")
    if sys.stdin.isatty():
        input("กด Enter เพื่อปิด")
