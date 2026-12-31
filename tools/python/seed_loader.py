#!/usr/bin/env python3
"""Seed the sResource singleton + async loader thread subsystem (the real IO/decompress path)."""
import sqlite3
con = sqlite3.connect("mt_framework_index.db")

PC = {}

PC["00f2de40"] = """sResource* FUN_00f2de40(this, param_2)  /* sResource::Initialize (singleton ctor) */
{
  *this = &PTR_FUN_016e47d8;              /* sResource vtable */
  /* build 1024-slot resource hash table (each slot 4 dwords, vtable &PTR_LAB_016e475c) */
  for (i=0x400; i>=0; i--) slot={&PTR_LAB_016e475c,0,0,0};
  DAT_0186e6a0 = this;                    /* GLOBAL sResource singleton */
  this[0x343f] = param_2;
  threadCount = clamp(config[DAT_0186e1b4+0x10018]-1, 1..3);  this[0x3429]=threadCount;
  set base path this[0x100c]="resource";  this[0x100d]="nativePC";
  GetCurrentDirectoryA(); FUN_00f2d4c0(cwd);   /* working-dir base */
  CreateThread(LAB_00f2d210, this);  this[0x3013]=h;  SetThreadIdealProcessor(h,3); /* dispatch thread */
  for (i=0; i<threadCount; i++)
     this[0x342a+i] = CreateThread(FUN_00f2c750, i);      /* loader/decompress workers */
  for (i=0; i<threadCount; i++) {
     this[0xd0b4/4 +i] = CreateEventA();   /* per-worker REQUEST event */
     this[0xd0c0/4 +i] = CreateEventA();   /* per-worker DONE event */
  }
  ResumeThread(dispatch); ResumeThread(each worker);
  return this;
}"""

PC["00f2c750"] = """undefined4 FUN_00f2c750(int workerIndex)  /* sResource LOADER WORKER THREAD */
{
  rm = DAT_0186e6a0;  ctxBase = rm+0xd0d8;
  for(;;) {
    WaitForSingleObject(rm[0xd0b4 + workerIndex*4], INFINITE);  /* request event */
    if (rm[0xc040]) return 0;                                   /* shutdown flag */
    ResetEvent(reqEvent);
    EnterCriticalSection(rm+0xd0dc);
    while (rm[0xd114]==0) {                       /* while not paused */
      job=0; head=rm[0xd10c];
      if (head < rm[0xd108]) {                    /* jobs available (ring at rm+0xd130, 0x18 each) */
        job = rm+0xd130 + head*0x18;
        if ((job->res[0x50]&1) || job[1] < rm[0xd104]) {   /* priority gate */
          rm[0xd10c]=head+1;  job[5] = job[5]&3 | workerIndex*4;
        } else { LeaveCS; ... }
      }
      LeaveCriticalSection;
      if (!job) break;
      res = job[0];                               /* resource object */
      if ((res[0x14]&1)==0) {                      /* not yet loaded */
        ctx = {vtable=&PTR_FUN_016e4700, base=ctxBase, job=job, ...};
        FUN_013e4a70(&ctx.ver, "1.2.1", 0x38);     /* MT Framework file format version */
        ok = (**(res + 0x28))(&ctx);               /* <<< VIRTUAL LOAD+DECOMPRESS (per resource type) */
        if (!ok) res[0x14] |= 0x10;                /* error bit */
        else res[0x14] = res[0x14]&0x7ff | (InterlockedIncrement(rm+0x25130)<<0xb); /* assign res id */
        FUN_013e5ed0(&ctx);                        /* ctx dtor */
      }
      EnterCS; job[4]=job[3]; job[5]|=1 (done bit); LeaveCS;
    }
    LeaveCriticalSection;
    SetEvent(rm[0xd0c0 + workerIndex*4]);           /* done event */
  }
}"""

meta = [
    ("00f2de40", "FUN_00f2de40", "sResource* FUN_00f2de40(this,param_2)", "resource",
     "sResource::Initialize (singleton ctor). Sets sResource vtable PTR_FUN_016e47d8; stores global "
     "singleton at DAT_0186e6a0; builds 1024-slot resource hash table (slot vtable PTR_LAB_016e475c); "
     "base paths 'resource'(+0x100c)/'nativePC'(+0x100d); thread count +0x3429=clamp(config-1,1..3); "
     "spawns dispatch thread LAB_00f2d210 (ideal proc 3) + 1..3 loader workers FUN_00f2c750, each with "
     "a request event (+0xd0b4+i*4) and done event (+0xd0c0+i*4)."),
    ("00f2c750", "FUN_00f2c750", "undefined4 FUN_00f2c750(int workerIndex)", "resource",
     "sResource LOADER/DECOMPRESS WORKER THREAD. Waits on request event, pops jobs from ring at "
     "rm+0xd130 (0x18-byte jobs: [0]=resource,[1]=priority,[2]=param,[3]/[4]=state,[5]=flags/thread). "
     "For unloaded resource (res[0x14]&1==0) builds stream context (vtable PTR_FUN_016e4700, format "
     "version '1.2.1') and makes the VIRTUAL load+decompress call (**(res+0x28))(&ctx). Success -> "
     "assign global res id via InterlockedIncrement(rm+0x25130); fail -> error bit 0x10. Marks job done, "
     "SetEvent done signal. THE ACTUAL IO/DECOMPRESS IS res-vtable+0x28 (per resource type; .arc = zlib)."),
    ("00f2d210", "thread_sResourceDispatch_LAB_00f2d210", None, "resource",
     "sResource dispatch/feed thread proc (started by FUN_00f2de40, ideal processor 3). Raw label - not "
     "auto-defined as a function by Ghidra. Feeds the job ring consumed by worker FUN_00f2c750."),
    ("013e4a70", "FUN_013e4a70", None, "resource",
     "Stream-context init helper; writes format version string '1.2.1' into the loader context."),
]
for addr,name,sig,sub,notes in meta:
    con.execute("UPDATE functions SET name=?, signature=?, pseudocode=?, subsystem=?, notes=?, "
                "decompiled=? WHERE addr=?",
                (name, sig, PC.get(addr), sub, notes, 1 if addr in PC else 0, addr))

strings = [
    ("016e47d8", "PTR_FUN_016e47d8 = sResource vtable"),
    ("016e475c", "PTR_LAB_016e475c = resource hash-slot vtable"),
    ("016e4700", "PTR_FUN_016e4700 = loader stream/IO context vtable"),
    ("0186e6a0", "DAT_0186e6a0 = global sResource singleton pointer"),
]
for addr,val in strings:
    con.execute("INSERT OR REPLACE INTO strings(addr,value) VALUES(?,?)", (addr,val))

xrefs = [
    ("00f2de40","00f2c750","sResource::Initialize -> CreateThread(loader worker)"),
    ("00f2de40","00f2d210","-> CreateThread(dispatch thread)"),
    ("00f2c750","013e4a70","worker -> stream ctx init (ver 1.2.1)"),
    ("00f2c750","016e4700","worker uses loader stream-context vtable"),
]
con.executemany("INSERT INTO xrefs(from_addr,to_addr,note) VALUES(?,?,?)", xrefs)
con.commit()
print("decompiled:", con.execute("SELECT COUNT(*) FROM functions WHERE decompiled=1").fetchone()[0])
print("resource subsystem:", con.execute("SELECT COUNT(*) FROM functions WHERE subsystem='resource'").fetchone()[0])
print("strings:", con.execute("SELECT COUNT(*) FROM strings").fetchone()[0])
print("xrefs:", con.execute("SELECT COUNT(*) FROM xrefs").fetchone()[0])
con.close()
