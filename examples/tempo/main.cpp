#define WITH_SDL
#include "../draw.hpp"
#include <time.h>
static unsigned total,beats;
static uint64_t last;
static bool tap(int x,int y) {
    if(y>=497) {
        if(x>240)return false;
        last=beats=total=0;
        return true;
    }
    struct timespec stamp{};
    clock_gettime(CLOCK_MONOTONIC,&stamp);
    uint64_t now=uint64_t(stamp.tv_sec)*1000+stamp.tv_nsec/1000000, dt=now-last;
    if(dt<155)return true;
    if(!last||dt>2400||beats>=10000) { total=0;beats=1; }
    else { total+=dt; ++beats; }
    last=now;
    return true;
}
static bool render(const char* path) {
    unsigned ink=0xf2f7f8, accent=0x9ce1cb, bg=0x101b21;
    rect(0,0,480,598,bg);
    if (!aya::label(24,18,432,60,27,ink,aya::tr("Tap along to the beat","跟着音乐打拍子","跟著音樂打拍子","音楽に合わせてタップ")))
        text(240,35,"TAP TEMPO",4,ink,2);
    for(unsigned i=0;i<4;++i)roundbox(161+i*42,96,32,7,3,beats&&(beats-1)%4==i?accent:0x33474e);
    disk(240,289,149,0x294044);disk(240,289,142,bg);
    disk(240,289,133,beats%2?0x21413e:0x192f33);
    text(240,201,"BPM",3,accent,2);
    char str[16]="---";
    if(total)snprintf(str,sizeof(str),"%u",(60000*(beats-1)+total/2)/total);
    text(240,252,str,10,ink);
    const char* hint = beats == 0 ? aya::tr("Tap to start","点按开始","點按開始","タップして開始")
        : beats == 1 ? aya::tr("Tap again","再点一次","再點一次","もう一度タップ")
        : aya::tr("Keep time","跟着节拍点按","跟著節拍點按","拍に合わせて");
    if (!aya::label(143,339,194,46,22,accent,hint))
        text(240,357,beats==0?"TAP":beats==1?"AGAIN":"KEEP TIME",3,accent);
    roundbox(24,501,208,71,14,0x2e444b);
    roundbox(248,501,208,71,14,accent);
    if (!aya::label(24,501,208,71,24,ink,aya::tr("Reset","重置","歸零","リセット")))
        text(128,527,"RESET",3,ink);
    if (!aya::label(248,501,208,71,24,bg,aya::tr("Exit","退出","離開","終了")))
        text(352,527,"EXIT",3,bg);
    return save(path);
}
int main(int argc,char**argv) {
    surface=SDL_CreateRGBSurface(0,480,598,32,0xff0000,0xff00,0xff,0);
    if(!surface)return 2;
    int result=aya::run(argc,argv,render,tap);
    SDL_FreeSurface(surface);
    return result;
}
