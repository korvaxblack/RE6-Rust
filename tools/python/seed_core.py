#!/usr/bin/env python3
"""Seed entry-point chain + core archive load-request cluster into the index."""
import sqlite3
con = sqlite3.connect("mt_framework_index.db")

PC = {}  # addr -> pseudocode C

PC["013fa71a"] = """void entry(void)
{
  ___security_init_cookie();
  ___tmainCRTStartup();   /* 013fa5ad */
  return;
}"""

PC["013fa5ad"] = """int ___tmainCRTStartup(void)  /* VS2010 CRT startup */
{
  GetStartupInfoW(&si);
  ...heap/mtinit/ioinit/setargv/setenvp/cinit...
  uVar2 = __wincmdln();
  local_24 = FUN_00454e20(0x400000,0,uVar2,si.wShowWindow); /* -> WinMain */
  _exit(local_24);
}"""

PC["00454e20"] = """undefined4 FUN_00454e20(hInstance=0x400000,0,cmdline,show)  /* WinMain */
{
  FUN_00f38090(0);            /* pre-init */
  FUN_0044e560();
  cVar1 = FUN_00f37e90(L"RESIDENT EVIL 6", L"RESIDENT EVIL 6",
                       &DAT_017c3428, hInstance, cmdline, show); /* app init */
  if (cVar1 == 0) { FUN_00f35b10(); return 1; }  /* init failed */
  uVar2 = FUN_00f35500();     /* MAIN LOOP */
  FUN_00f35b10();             /* shutdown */
  return uVar2;
}"""

PC["00589d80"] = """void __thiscall FUN_00589d80(this,name,param_3,char flag) /* arc load-request ENQUEUE */
{
  if (name != 0) {
    for (g=0; g<9; g++)                     /* already registered in any of 9 groups? */
      if (FUN_00589c60(g,name)) return;
    req = FUN_00e680d0(0x18);               /* alloc 0x18 archive-request obj */
    *req = &PTR_LAB_015228f0;               /* vtable */
    req[1] = refcounted("arc\\\\DX9\\\\" + name);
    req[2] = 0;
    req[3] = flag ? 3 : 1;                  /* initial state */
    req[4] = param_3;
    req[5] = 0xffffffff;
    /* append req to dynamic array of active group (this+0x304b0), grow via FUN_004509e0 */
  }
}"""

PC["00589c60"] = """undefined4 __thiscall FUN_00589c60(this,group_index,name) /* arc registry LOOKUP */
{
  build "arc\\\\DX9\\\\" + name;
  n = this[0x30400 + group*0x14];
  list = this[0x3040c + group*0x14];
  for each entry in list:
     if strcmp(entry.name, name)==0:
        if (entry[+0xc]==0) entry[+0xc]=3;   /* mark load-requested */
        return 1;
  return 0;
}"""

PC["0058ab50"] = """undefined4 __fastcall FUN_0058ab50(this)  /* demo-stage arc lookup */
{
  build "s%04dDemo" using stage id; prefix "arc\\\\DX9\\\\";
  scan this[0x304ac] list (count this[0x304a0]) by name;
  return matching entry[+8], else 0;
}"""

PC["00589920"] = """void FUN_00589920(param_1,param_2)  /* arc path reset/assign helper */
{
  release refcounted string in *param_1 (InterlockedDecrement);
  assign "arc\\\\DX9\\\\"; concat param_2;
}"""

meta = [
    ("013fa71a", "entry",            "void entry(void)", "entry",
     "CRT entry @013fa71a. Calls ___security_init_cookie + ___tmainCRTStartup (013fa5ad)."),
    ("013fa5ad", "___tmainCRTStartup","int ___tmainCRTStartup(void)", "entry",
     "VS2010 CRT startup. Inits heap/args/env then calls WinMain FUN_00454e20(0x400000,...)."),
    ("00454e20", "FUN_00454e20",     "int WinMain(HINSTANCE,int,LPSTR,int)", "bootstrap",
     "WinMain. init=FUN_00f37e90(L\"RESIDENT EVIL 6\"), MAIN LOOP=FUN_00f35500, shutdown=FUN_00f35b10."),
    ("00f37e90", "FUN_00f37e90",     None, "app",
     "MT Framework app init (title 'RESIDENT EVIL 6'); returns bool success. Called from WinMain."),
    ("00f35500", "FUN_00f35500",     None, "app",
     "MT Framework MAIN LOOP; returns process exit code. Called from WinMain after init."),
    ("00f35b10", "FUN_00f35b10",     None, "app",
     "MT Framework shutdown/cleanup. Called from WinMain on exit or init-failure."),
    ("00589d80", "FUN_00589d80",     "void FUN_00589d80(this,name,void* param_3,char flag)", "archive",
     "ARC load-request ENQUEUE. Dedupes across 9 groups via FUN_00589c60; allocs 0x18 request obj "
     "(vtable PTR_LAB_015228f0), path 'arc\\\\DX9\\\\'+name, state=flag?3:1; appends to active group array."),
    ("00589c60", "FUN_00589c60",     "undefined4 FUN_00589c60(this,int group_index,name)", "archive",
     "ARC registry LOOKUP in group. strcmp name vs entries; on hit sets entry[+0xc]=3 (load-requested), returns 1."),
    ("0058ab50", "FUN_0058ab50",     "undefined4 FUN_0058ab50(this)", "archive",
     "Demo-stage arc lookup: builds 's%04dDemo' under 'arc\\\\DX9\\\\', scans list at this+0x304ac, returns entry[+8]."),
    ("00589920", "FUN_00589920",     "void FUN_00589920(void** param_1,param_2)", "archive",
     "ARC path reset/assign helper: releases old refcounted string, assigns 'arc\\\\DX9\\\\'+param_2."),
]

for addr, name, sig, sub, notes in meta:
    con.execute(
        "UPDATE functions SET name=?, signature=?, pseudocode=?, subsystem=?, "
        "notes=?, decompiled=1 WHERE addr=?",
        (name, sig, PC.get(addr), sub, notes, addr))

xrefs = [
    ("013fa71a", "013fa5ad", "entry -> ___tmainCRTStartup"),
    ("013fa5ad", "00454e20", "CRT startup -> WinMain"),
    ("00454e20", "00f37e90", "WinMain -> app init"),
    ("00454e20", "00f35500", "WinMain -> MAIN LOOP"),
    ("00454e20", "00f35b10", "WinMain -> shutdown"),
    ("00589d80", "00589c60", "enqueue -> registry lookup (dedupe)"),
]
con.executemany("INSERT INTO xrefs(from_addr,to_addr,note) VALUES(?,?,?)", xrefs)

con.commit()
print("decompiled fns:", con.execute(
    "SELECT COUNT(*) FROM functions WHERE decompiled=1").fetchone()[0])
print("by subsystem:")
for row in con.execute(
    "SELECT subsystem,COUNT(*) FROM functions WHERE subsystem IS NOT NULL "
    "GROUP BY subsystem ORDER BY subsystem"):
    print("  ", row[0], row[1])
print("xrefs:", con.execute("SELECT COUNT(*) FROM xrefs").fetchone()[0])
con.close()
