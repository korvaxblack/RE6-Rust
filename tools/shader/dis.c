#include <windows.h>
#include <stdio.h>
typedef struct ID3DXBuffer ID3DXBuffer;
typedef struct { void* QI; ULONG (__stdcall*AddRef)(void*); ULONG (__stdcall*Release)(void*); void* (__stdcall*GetBufferPointer)(void*); DWORD (__stdcall*GetBufferSize)(void*);} BufVtbl;
typedef HRESULT (WINAPI *DIS)(const DWORD*, BOOL, LPCSTR, ID3DXBuffer**);
int main(int argc,char**argv){
  HMODULE m=LoadLibraryA("d3dx9_43.dll"); if(!m){printf("noload\n");return 1;}
  DIS f=(DIS)GetProcAddress(m,"D3DXDisassembleShader");
  FILE*fp=fopen(argv[1],"rb"); fseek(fp,0,2); long n=ftell(fp); fseek(fp,0,0);
  DWORD*b=malloc(n); fread(b,1,n,fp); fclose(fp);
  ID3DXBuffer*o=0; HRESULT hr=f(b,FALSE,NULL,&o);
  if(hr){printf("hr %lx\n",hr);return 1;}
  BufVtbl*v=*(BufVtbl**)o; fwrite(v->GetBufferPointer(o),1,v->GetBufferSize(o)-1,stdout); return 0;}
