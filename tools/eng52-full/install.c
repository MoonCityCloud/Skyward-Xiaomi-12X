// Xiaomi 12X CN engineering package. Raw ZIP64 members, no shell or arbitrary paths.
// SHA-256 per FIPS 180-4. All offsets, sizes, targets and digests compiled in.
#define _GNU_SOURCE
#define _FILE_OFFSET_BITS 64
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdint.h>
#include <string.h>
#include <stdlib.h>
#include <stdarg.h>
#include <sys/types.h>
#include <sys/stat.h>
#include <sys/ioctl.h>
#include <linux/fs.h>
#include <unistd.h>
#include <dirent.h>
#include <sys/sysmacros.h>
#ifdef __ANDROID__
#include <sys/system_properties.h>
#endif
typedef struct {const char *name;uint64_t offset,size;const char *sha;} part;
static const part parts[]={
#include "parts.h"
};
enum {N=sizeof(parts)/sizeof(parts[0])};
_Static_assert(N==23 && sizeof(off_t)==8,"invalid layout");
static unsigned char block[1024*1024];
static int ui=1;
static void msg(const char *fmt,...){
 char text[384];va_list v;va_start(v,fmt);vsnprintf(text,sizeof(text),fmt,v);va_end(v);
 dprintf(ui,"ui_print %s\nui_print\n",text);
}
static void stop(const char *why,const char *where){
 msg("STOP: %s (%s). Do not reboot after a partial write.",why,where);exit(1);
}
static uint32_t rr(uint32_t x,int n){return x>>n | x<<(32-n);}
static void hashblock(uint32_t *s,const uint8_t *p){
 static const uint32_t k[64]={
  0x428a2f98,0x71374491,0xb5c0fbcf,0xe9b5dba5,0x3956c25b,0x59f111f1,0x923f82a4,0xab1c5ed5,
  0xd807aa98,0x12835b01,0x243185be,0x550c7dc3,0x72be5d74,0x80deb1fe,0x9bdc06a7,0xc19bf174,
  0xe49b69c1,0xefbe4786,0x0fc19dc6,0x240ca1cc,0x2de92c6f,0x4a7484aa,0x5cb0a9dc,0x76f988da,
  0x983e5152,0xa831c66d,0xb00327c8,0xbf597fc7,0xc6e00bf3,0xd5a79147,0x06ca6351,0x14292967,
  0x27b70a85,0x2e1b2138,0x4d2c6dfc,0x53380d13,0x650a7354,0x766a0abb,0x81c2c92e,0x92722c85,
  0xa2bfe8a1,0xa81a664b,0xc24b8b70,0xc76c51a3,0xd192e819,0xd6990624,0xf40e3585,0x106aa070,
  0x19a4c116,0x1e376c08,0x2748774c,0x34b0bcb5,0x391c0cb3,0x4ed8aa4a,0x5b9cca4f,0x682e6ff3,
  0x748f82ee,0x78a5636f,0x84c87814,0x8cc70208,0x90befffa,0xa4506ceb,0xbef9a3f7,0xc67178f2};
 uint32_t w[64],a=s[0],b=s[1],c=s[2],d=s[3],e=s[4],f=s[5],g=s[6],h=s[7];
 for(int i=0;i<16;i++){uint32_t x;memcpy(&x,p+4*i,4);w[i]=__builtin_bswap32(x);}
 for(int i=16;i<64;i++){
  uint32_t x=w[i-15],y=w[i-2];
  w[i]=w[i-16]+(rr(x,7)^rr(x,18)^(x>>3))+w[i-7]+(rr(y,17)^rr(y,19)^(y>>10));
 }
 for(int i=0;i<64;i++){
  uint32_t t=h+(rr(e,6)^rr(e,11)^rr(e,25))+((e&f)^(~e&g))+k[i]+w[i];
  uint32_t u=(rr(a,2)^rr(a,13)^rr(a,22))+((a&b)^(a&c)^(b&c));
  h=g;g=f;f=e;e=d+t;d=c;c=b;b=a;a=t+u;
 }
 s[0]+=a;s[1]+=b;s[2]+=c;s[3]+=d;s[4]+=e;s[5]+=f;s[6]+=g;s[7]+=h;
}
static void copycheck(const part *p,int input,uint64_t start,int output,uint64_t dst){
 uint32_t state[8]={0x6a09e667,0xbb67ae85,0x3c6ef372,0xa54ff53a,0x510e527f,0x9b05688c,0x1f83d9ab,0x5be0cd19};
 if(!p->size||p->size%4096)stop("bad size",p->name);
 for(uint64_t off=0;off<p->size;){
  size_t left=p->size-off,n=left>sizeof block?sizeof block:left;
  size_t got=0;
  while(got<n){
   ssize_t r=pread(input,block+got,n-got,start+off+got);
   if(r<0&&errno==EINTR)continue;
   if(r<=0)stop("short input",p->name);
   got+=r;
  }
  for(size_t j=0;j<n;j+=64)hashblock(state,block+j);
  if(output>=0){
   size_t sent=0;
   while(sent<n){
    ssize_t w=pwrite(output,block+sent,n-sent,dst+off+sent);
    if(w<0&&errno==EINTR)continue;
    if(w<=0)stop("write error",p->name);
    sent+=w;
   }
  }
  off+=n;
  if(!(off%((uint64_t)1024*1024*1024)))msg("%s %llu MiB",p->name,(unsigned long long)(off>>20));
 }
 uint8_t pad[64]={0x80};uint64_t len=__builtin_bswap64(p->size*8);memcpy(pad+56,&len,8);
 hashblock(state,pad);
 char s[65];
 for(int i=0;i<8;i++)snprintf(s+i*8,9,"%08x",state[i]);
 if(strcmp(s,p->sha))stop("SHA-256 mismatch",p->name);
 if(output>=0&&fsync(output))stop("sync failed",p->name);
 msg("SHA-256 OK %s",p->name);
}
static void verify(int input){
 for(int i=0;i<N;i++)copycheck(&parts[i],input,parts[i].offset,-1,0);
}
#include <linux/input.h>
#include <poll.h>
#include <time.h>
enum {CANCEL=0,KEEP=1,ERASE=2};
static int choose(int state,int key) {
 if(state==0) return key==KEY_VOLUMEUP?KEEP:key==KEY_VOLUMEDOWN?ERASE:CANCEL;
 if(state==KEEP) return key==KEY_VOLUMEUP?KEEP:CANCEL;
 if(state==ERASE) return key==KEY_VOLUMEDOWN?ERASE:CANCEL;
 return CANCEL;
}
static int64_t mono_ms(void){
 struct timespec ts;
 if(clock_gettime(CLOCK_MONOTONIC,&ts))return -1;
 return (int64_t)ts.tv_sec*1000+ts.tv_nsec/1000000;
}
static int next_key(struct pollfd *fds,int count,int ms){
 int64_t start=mono_ms();
 if(start<0)return 0;
 int held=0,who=-1;
 for(;;){
  int64_t elapsed=mono_ms()-start;
  if(elapsed<0||elapsed>=ms)return 0;
  int n=poll(fds,count,ms-(int)elapsed);
  if(n<0&&errno==EINTR)continue;
  if(n<=0)return 0;
  for(int i=0;i<count;i++){
   if(fds[i].revents&(POLLNVAL|POLLERR|POLLHUP))return 0;
   if(!(fds[i].revents&POLLIN))continue;
   struct input_event e;
   ssize_t nr=read(fds[i].fd,&e,sizeof e);
   if(nr<0&&(errno==EAGAIN||errno==EINTR))continue;
   if(nr!=sizeof e)return 0;
   if(e.type==EV_SYN&&e.code==SYN_DROPPED)return 0;
   if(e.type!=EV_KEY||!(e.code==KEY_VOLUMEUP||e.code==KEY_VOLUMEDOWN))continue;
   if(e.value==1){if(held)return 0;held=e.code;who=i;}
   else if(e.value==0&&held){if(held!=e.code||who!=i)return 0;return held;}
  }
 }
}
static int clean_bcb(int fd,unsigned char *raw) {
 if(pread(fd,raw,2048,0)!=2048)return 0;
 for(int i=0;i<832;i++)if((i<32||i>=64)&&raw[i]!=0)return 0;
 return 1;
}
static int queue_reset(int fd) {
 unsigned char raw[2048],saved[2048],got[2048];
 if(!clean_bcb(fd,raw))return 0;
 memcpy(saved,raw,2048);
 memcpy(raw,"boot-recovery",sizeof "boot-recovery");
 memcpy(raw+64,"recovery\n--wipe_data\n",sizeof "recovery\n--wipe_data\n");
 if(pwrite(fd,raw,2048,0)==2048&&!fsync(fd)&&pread(fd,got,2048,0)==2048&&!memcmp(raw,got,2048))return 1;
 if(pwrite(fd,saved,2048,0)!=2048||fsync(fd)||pread(fd,got,2048,0)!=2048||memcmp(saved,got,2048))return -1;
 return 0;
}
#ifndef LAB_FIXTURE
static int ask_keys(int state){
 struct pollfd fds[32];int count=0,up=0,down=0;
 for(int i=0;i<64&&count<32;i++){
  char name[64];snprintf(name,sizeof name,"/dev/input/event%d",i);
  int fd=open(name,O_RDONLY|O_CLOEXEC|O_NONBLOCK);
  if(fd<0)continue;
  unsigned char bits[KEY_MAX/8+1]={0};
  if(ioctl(fd,EVIOCGBIT(EV_KEY,sizeof bits),bits)<=0){close(fd);continue;}
  int u=bits[KEY_VOLUMEUP/8]&(1<<(KEY_VOLUMEUP%8)),d=bits[KEY_VOLUMEDOWN/8]&(1<<(KEY_VOLUMEDOWN%8));
  if(!u&&!d){close(fd);continue;}
  fds[count++]=(struct pollfd){.fd=fd,.events=POLLIN};
  up|=u;down|=d;
 }
 if(!up||!down)stop("Volume keys unavailable. No write","input");
 if(!state){
  msg("ENG52 FULL. CN 2112123AC A only. 23 images incl. XBL / ABL / TZ.");
  msg("Same firmware family only. Never downgrade. Back up first.");
  msg("音量+ 保留数据 KEEP | 音量- 清除全部数据 ERASE");
  msg("Press and release. Timeout cancels. 90s.");
 }else if(state==KEEP){
  msg("再次按音量+ 确认刷入并保留数据，音量- 取消");
  msg("VOL+ again to flash and KEEP. VOL- cancels.");
 }else{
  msg("警告：将清除全部应用、照片和内部存储！");
  msg("再次按音量- 确认清除。音量+ 取消。");
  msg("VOL- again to ERASE ALL on next boot. VOL+ cancels.");
 }
 int key=next_key(fds,count,90000);
 for(int i=0;i<count;i++)close(fds[i].fd);
 int mode=choose(state,key);
 if(mode==CANCEL)stop("Cancelled or timed out. Nothing written","choice");
 return mode;
}
static int selection(void){
 int mode=ask_keys(CANCEL);
 msg("Release both keys. Wait for confirmation / 松开按键，等候确认");
 usleep(1200000);
 return ask_keys(mode);
}
#else
static int fakekey(int key,int release){
 int pair[2];if(pipe(pair))return -1;
 struct input_event seq[3]={{.type=EV_KEY,.code=key,.value=1},{.type=EV_KEY,.code=key,.value=2},{.type=EV_KEY,.code=key,.value=0}};
 size_t n=(release?3:2)*sizeof(*seq);
 if(write(pair[1],seq,n)!=n)return -1;
 struct pollfd p={.fd=pair[0],.events=POLLIN};int got=next_key(&p,1,30);
 close(pair[0]);close(pair[1]);return got;
}
static void check_choice(void){
 if(choose(0,fakekey(KEY_VOLUMEUP,1))!=KEEP||choose(0,fakekey(KEY_VOLUMEDOWN,1))!=ERASE||
    choose(0,fakekey(KEY_VOLUMEDOWN,0))!=CANCEL||choose(KEEP,KEY_VOLUMEUP)!=KEEP||
    choose(ERASE,KEY_VOLUMEDOWN)!=ERASE||choose(ERASE,KEY_VOLUMEUP)||choose(KEEP,KEY_VOLUMEDOWN)||
    choose(0,0)||choose(KEEP,0)||choose(ERASE,0))exit(41);
 int fd=open("/tmp/eng52-reset-test",O_CREAT|O_EXCL|O_RDWR,0600);
 unsigned char before[4096]={0},after[4096];
 memset(before+832,0x74,sizeof(before)-832);before[32]=0x41;
 if(fd<0||write(fd,before,sizeof before)!=sizeof before||queue_reset(fd)!=1||queue_reset(fd)!=0||
    pread(fd,after,sizeof after,0)!=sizeof after)exit(42);
 strcpy((char*)before,"boot-recovery");strcpy((char*)before+64,"recovery\n--wipe_data\n");
 if(memcmp(before,after,sizeof before))exit(43);
 close(fd);unlink("/tmp/eng52-reset-test");
 msg("CHOICE_AND_BCB_FIXTURE_OK");
}
#endif
#if defined(__ANDROID__) && !defined(LAB_FIXTURE)
static int prop(const char *k,const char *want){
 char x[PROP_VALUE_MAX]={0};return __system_property_get(k,x)>0&&!strcmp(x,want);
}
static int blockfd(const char *name,int how,uint64_t size,struct stat *st){
 char path[160];snprintf(path,sizeof path,"/dev/block/by-name/%s",name);
 int f=open(path,how|O_CLOEXEC);uint64_t n=0;
 if(f<0||fstat(f,st)||!S_ISBLK(st->st_mode)||ioctl(f,BLKGETSIZE64,&n)||(size?n!=size:n<65536))stop("busy, absent or wrong partition",name);
 return f;
}
/* Some unlocked CN psyche bootloaders only export vbmeta.device_state.
 * Require orange, explicit unlocked evidence, and no contradictory lock signal.
 * The installer also checks product, country, active slot, battery, misc and devices. */
static int psyche_unlocked(const char *state,const char *flash,const char *vbmeta){
 if(strcmp(state,"orange"))return 0;
 if(*flash&&strcmp(flash,"0"))return 0;
 if(*vbmeta&&strcmp(vbmeta,"unlocked"))return 0;
 return !strcmp(flash,"0")||!strcmp(vbmeta,"unlocked");
}

static void gate(void){
 if(getuid()||(access("/system/bin/recovery",X_OK)&&access("/sbin/recovery",X_OK)))stop("recovery only","environment");
 if(!(prop("ro.product.device","psyche")||prop("ro.product.vendor.device","psyche")||prop("ro.build.product","psyche")))stop("wrong device","psyche");
 if(!prop("ro.boot.hwc","CN")||!prop("ro.boot.slot_suffix","_a"))stop("Chinese variant and active A required","CN");
 char verified[PROP_VALUE_MAX]={0},flash[PROP_VALUE_MAX]={0},vbstate[PROP_VALUE_MAX]={0};
 __system_property_get("ro.boot.verifiedbootstate",verified);
 __system_property_get("ro.boot.flash.locked",flash);
 __system_property_get("ro.boot.vbmeta.device_state",vbstate);
 if(!psyche_unlocked(verified,flash,vbstate))stop("unlocked bootloader required","lock");
 FILE *cap=fopen("/sys/class/power_supply/battery/capacity","r");
 if(!cap)cap=fopen("/sys/class/power_supply/bms/capacity","r");
 int pc=0;if(!cap||fscanf(cap,"%d",&pc)!=1||pc<60||pc>100)stop("charge to 60% or higher","battery");
 fclose(cap);
 struct stat m;int fd=blockfd("misc",O_RDONLY,0,&m);
 uint8_t state[64];if(pread(fd,state,64,32768)!=64)stop("cannot check virtual A/B","misc");close(fd);
 uint32_t magic;memcpy(&magic,state+1,4);
 uint8_t blank[64]={0};
 if(memcmp(state,blank,64)&&(!state[0]||state[0]>2||magic!=0x56740ab0||state[5]!=0))stop("snapshot or unknown state","misc");
}
static void install(int input,int mode){
 int targets[N];struct stat st[N];gate();
 int misc=-1;struct stat misc_stat;
 misc=blockfd("misc",mode==ERASE?O_RDWR:O_RDONLY,0,&misc_stat);
 unsigned char bcb[2048];
 if(!clean_bcb(misc,bcb))stop("Recovery already has a pending request. Use local installation","misc");
 if(mode==ERASE){
  struct stat d,m;
  int data=blockfd("userdata",O_RDONLY,0,&d);
  int md=blockfd("metadata",O_RDONLY,0,&m);
  uint64_t n=0,l=0;
  if(ioctl(data,BLKGETSIZE64,&n)||ioctl(md,BLKGETSIZE64,&l)||n<(64ULL<<30)||n>(256ULL<<30)||l<(8ULL<<20)||l>(1ULL<<30)||d.st_rdev==m.st_rdev)stop("unexpected data layout","wipe");
  close(data);close(md);
 }
 for(int i=0;i<N;i++){
  targets[i]=blockfd(parts[i].name,O_RDWR|O_EXCL,parts[i].size,&st[i]);
  if(st[i].st_rdev==misc_stat.st_rdev)stop("misc alias",parts[i].name);
  for(int j=0;j<i;j++)if(st[i].st_rdev==st[j].st_rdev)stop("duplicate device",parts[i].name);
  char path[192];snprintf(path,sizeof path,"/sys/dev/block/%u:%u/holders",major(st[i].st_rdev),minor(st[i].st_rdev));
  DIR *holders=opendir(path);if(!holders)stop("missing sysfs",parts[i].name);
  struct dirent *e;errno=0;
  while((e=readdir(holders)))if(e->d_name[0]!='.')stop("active device-mapper holder",parts[i].name);
  if(errno)stop("cannot read holders",parts[i].name);
  closedir(holders);
  int ro=1;if(ioctl(targets[i],BLKROGET,&ro)||ro)stop("read-only device",parts[i].name);
 }
 msg("Checking installed boot firmware family before writing.");
 for(int i=0;i<17;i++){
  const char *n=parts[i].name;
  if(!strcmp(n,"xbl_a")||!strcmp(n,"xbl_config_a")||!strcmp(n,"abl_a")||!strcmp(n,"tz_a")||!strcmp(n,"keymaster_a")){
   msg("Current %s must match the tested base.",n);copycheck(parts+i,targets[i],0,-1,0);
  }
 }
 gate();
 msg("Writing 17 base firmware, 5 boot images and super LAST. Do not disconnect.");
 for(int i=0;i<N;i++){
  const part *p=&parts[i];msg("Writing [%d/23] %s",i+1,p->name);
  copycheck(p,input,p->offset,targets[i],0);
  msg("Readback %s",p->name);copycheck(p,targets[i],0,-1,0);
 }
 for(int i=0;i<N;i++)close(targets[i]);
 if(mode==ERASE){
  if(strcmp(parts[N-1].name,"super"))stop("incorrect image order","super");
  int ok=queue_reset(misc);
  if(ok<0)stop("Reset request uncertain. Do not reboot. Inspect misc","BCB");
  if(ok!=1)stop("23/23 OK but data reset NOT scheduled","BCB");
  msg("23/23 OK. ERASE scheduled. Reboot to SYSTEM, Skyward will reset.");
  msg("已登记清除数据。请选重启到系统，下次由 Skyward 清除。");
 }else{
  msg("23/23 OK. KEEP. Data retained. No reset requested.");
  msg("已保留数据，请手动重启到系统。");
 }
 close(misc);
}
int main(int argc,char **argv){
 int dry=argc==3&&!strcmp(argv[1],"--verify");
 if(!dry){
  if(argc!=4||strcmp(argv[1],"3"))return 2;
  char *end=0;long n=strtol(argv[2],&end,10);
  if(n<1||n>65535||*end||fcntl(n,F_GETFD)<0)return 2;
  ui=(int)n;gate();
 }
 int input=open(argv[dry?2:3],O_RDONLY|O_CLOEXEC);
 if(input<0)stop("cannot open ZIP","input");
 msg("Xiaomi 12X / OS4.0.100.1.XLDCNXM Beta / ENG52 FULL");
 msg("Selenopolis Nephele & Codex Astra");
 int mode=dry?CANCEL:selection();
 msg("Checking all 23 source images before any write.");
 verify(input);
 if(!dry)install(input,mode);
 close(input);return 0;
}
#else
// Separate test program, compiled only for an isolated VM with file fixtures.
int main(int argc,char **argv){
 if(argc!=3)return 8;
 check_choice();
 int f=open(argv[1],O_RDONLY),g=open(argv[2],O_RDWR);
 if(f<0||g<0)return 9;
 verify(f);uint64_t addr=0;
 for(int i=0;i<N;i++){
  copycheck(parts+i,f,parts[i].offset,g,addr);
  copycheck(parts+i,g,addr,-1,0);addr+=parts[i].size;
 }
 msg("FIXTURE_PASSED");return 0;
}
#endif
