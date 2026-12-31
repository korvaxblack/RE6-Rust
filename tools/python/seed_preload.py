#!/usr/bin/env python3
"""Seed the scene preload dispatcher + config accessors + localized-name builder."""
import sqlite3
con = sqlite3.connect("mt_framework_index.db")

PC = {}

PC["00589fe0"] = """void FUN_00589fe0(this)  /* SCENE RESOURCE-GROUP PRELOAD DISPATCHER */
{
  FUN_00588c30(1);
  uint flags = this[0xc12d];   /* per-scene group bitmask */
  /* each set bit enqueues a named arc group (raw + localized variant): */
  if (flags&0x0001) load "Title"/"TrialTitle"        /* +_lang via FUN_0056dd50 */
  if (flags&0x0002) load "coreEff", DAT_01522b74, +_lang;  FUN_00599810(0xb..0xe)
  if (flags&0x0004) load "Scenario"
  if (flags&0x0008) load "Custom"      (+_lang)
  if (flags&0x0010) load "Credit"      (+_lang)
  if (flags&0x0020) load "Record"      (+_lang)
  if (flags&0x0040) load "Collection"  (+_lang) + "FigSnd"(FUN_0056dde0)
  if (flags&0x0080) load "Cutscenes"   (+_lang)
  if (flags&0x0100) load "Result"/"TutoEnd"/"ResultSiege"/"ResultDlc" + "ResultBg%02d%02d"
  if (flags&0x0200) load "Staffroll%02d" + "Credit"
  if (flags&0x0400) load "EndLogo"
  if (flags&0x1000|0x20000) load "Merce" (+_lang)
  if (flags&0x2000) load "Slayers"(+_lang)  if(0x4000) "Stand"  if(0x8000) "Ustanak"  if(0x10000) "Siege"
  FUN_00589250();   /* flush/kick load queue */
}"""

PC["0056dd50"] = """undefined1* FUN_0056dd50(this,name)  /* localized arc-name builder */
{
  lang = clamp(this[... +0x98], 0..10);
  enter CS;
  suffix = FUN_0058e950(lang);                 /* language code string */
  sprintf(this+0x4ec70, "%s_%s", name, suffix); /* e.g. "Title_eng" */
  leave CS;
  return (char*)(this+0x4ec70)+8;              /* refcounted string body */
}"""

PC["00f35c30"] = """undefined4 FUN_00f35c30(this,param_2,title,hInstance)  /* window + display init */
{
  res = FUN_00ee1550(&tmp,"DISPLAY","Resolution","1920x1080"); /* config string */
  parse "WxH" -> w,h; clamp 640..8192;
  x = FUN_00ee15c0("Window","MainX",0x20);  y = FUN_00ee15c0("Window","MainY",0x20);
  AdjustWindowRect; hWnd = CreateWindowExW(title,...); store this+300;
  if (this+0x265f) create "SubDisplay" child window -> this+0x130;
  ImmGetDefaultIMEWnd; ShowWindow; UpdateWindow;  return 1;
}"""

meta = [
    ("00f35c30", "FUN_00f35c30", "undefined4 FUN_00f35c30(this,param_2,LPCWSTR title,HINSTANCE)", "app",
     "Window + display init. Reads DISPLAY/Resolution (default 1920x1080) + Window/MainX,MainY via config "
     "accessors FUN_00ee1550/FUN_00ee15c0; parses WxH clamp 640..8192; CreateWindowExW main (+optional SubDisplay)."),
    ("00ee1550", "FUN_00ee1550", "int* FUN_00ee1550(out,section,key,default)", "config",
     "MT Framework config STRING get: (section,key,default) -> refcounted string entry."),
    ("00ee15c0", "FUN_00ee15c0", "int FUN_00ee15c0(section,key,int default)", "config",
     "MT Framework config INT get: (section,key,default) -> int."),
    ("00589fe0", "FUN_00589fe0", "void FUN_00589fe0(this)", "archive",
     "SCENE RESOURCE-GROUP PRELOAD DISPATCHER. Bitmask this[0xc12d] selects named arc groups "
     "(Title/TrialTitle, coreEff, Scenario, Custom, Credit, Record, Collection+FigSnd, Cutscenes, "
     "Result*, Staffroll, EndLogo, Merce, Slayers, Stand, Ustanak, Siege); each enqueues raw name via "
     "FUN_00589d80 + localized '%s_%s' variant via FUN_0056dd50; ends FUN_00589250 (queue flush)."),
    ("0056dd50", "FUN_0056dd50", "char* FUN_0056dd50(this,name)", "archive",
     "Localized arc-name builder: sprintf '%s_%s' = name + language suffix FUN_0058e950(lang 0..10). "
     "e.g. 'Title' -> 'Title_<lang>'. CS-guarded."),
    ("0058e950", "FUN_0058e950", "char* FUN_0058e950(int langIndex)", "archive",
     "Language-code suffix lookup by index (0..10); used by FUN_0056dd50 for localized arc names. [not decompiled]"),
    ("00589250", "FUN_00589250", None, "archive",
     "Load-queue flush/kick called at end of scene preload dispatcher FUN_00589fe0. [not decompiled]"),
]
for addr,name,sig,sub,notes in meta:
    con.execute("UPDATE functions SET name=?, signature=?, pseudocode=?, subsystem=?, notes=?, "
                "decompiled=? WHERE addr=?",
                (name, sig, PC.get(addr), sub, notes, 1 if addr in PC else 0, addr))

xrefs = [
    ("00f37e90","00f35c30","app init -> window/display init"),
    ("00f35c30","00ee1550","-> config string get"),
    ("00f35c30","00ee15c0","-> config int get"),
    ("00589fe0","00589d80","preload dispatcher -> arc enqueue"),
    ("00589fe0","0056dd50","-> localized name builder"),
    ("00589fe0","00589250","-> load-queue flush"),
    ("0056dd50","0058e950","-> language suffix lookup"),
]
con.executemany("INSERT INTO xrefs(from_addr,to_addr,note) VALUES(?,?,?)", xrefs)
con.commit()
print("decompiled:", con.execute("SELECT COUNT(*) FROM functions WHERE decompiled=1").fetchone()[0])
print("archive subsystem:", con.execute("SELECT COUNT(*) FROM functions WHERE subsystem='archive'").fetchone()[0])
print("xrefs:", con.execute("SELECT COUNT(*) FROM xrefs").fetchone()[0])
con.close()
