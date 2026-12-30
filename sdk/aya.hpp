#pragma once
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <unistd.h>
namespace aya {
constexpr int width=480,height=598;
// ISO/BCP 47 tags supplied at launch. Do not use the C runtime's locale.
inline const char* language() {
    const char* tag = std::getenv("AYA_LANG");
    return tag && (!std::strcmp(tag,"zh-CN") || !std::strcmp(tag,"zh-TW") ||
                   !std::strcmp(tag,"ja")) ? tag : "en";
}
inline const char* tr(const char* en, const char* zhCN=nullptr,
                      const char* zhTW=nullptr, const char* ja=nullptr) {
    const char* tag = language();
    const char* value = !std::strcmp(tag,"zh-CN") ? zhCN : !std::strcmp(tag,"zh-TW") ? zhTW :
                        !std::strcmp(tag,"ja") ? ja : en;
    return value && *value ? value : en;
}
inline bool labels_supported() {
    const char* v = std::getenv("AYA_LABELS");
    return v && !std::strcmp(v,"1");
}

namespace detail {
    // Each frame carries at most 16 plain-text labels. No font files on the SD card.
    inline char lines[4096];
    inline unsigned used = 0, count = 0;
}

// Center one UTF-8 line in a rectangle. Call inside draw(), after painting the background.
// False means the panel is older or the label exceeds the protocol limits.
inline bool label(int x,int y,int w,int h,int px,unsigned rgb,const char* text) {
    if (!labels_supported() || detail::count >= 16 || !text || !*text ||
        x < 0 || x >= width || y < 0 || y >= height || w < 1 || w > width-x ||
        h < 1 || h > height-y || px < 10 || px > 64 || rgb > 0xffffff) return false;
    for (unsigned i = 0; text[i]; ++i) {
        unsigned char c = text[i];
        if (i >= 192 || c < 32 || c == 127) return false;
    }
    auto left = sizeof(detail::lines) - detail::used;
    int n = std::snprintf(detail::lines+detail::used,left,"L %d %d %d %d %d %06x %s\n",
                          x,y,w,h,px,rgb,text);
    if (n <= 0 || static_cast<unsigned>(n) >= left) return false;
    detail::used += n;
    ++detail::count;
    return true;
}

// Render your first frame at sequence 0. tap returns false to close.
// draw writes a complete 480 x 598 bitmap to the supplied path.
template<class Draw,class Tap> int run(int argc,char**argv,Draw draw,Tap tap) {
    if(argc!=3||strcmp(argv[1],"--session"))return 1;
    char* end=nullptr;
    unsigned long id=strtoul(argv[2],&end,10);
    if(!id||!end||*end)return 1;
    unsigned seq=0;
    for(;;) {
        detail::used = detail::count = 0;
        if(!draw("frame.part")||rename("frame.part","frame.bmp"))return 2;
        FILE* f=fopen("info.part","w");
        if(!f)return 3;
        bool sent = fprintf(f,"FRAME %lu %u %u\n",id,seq,seq) > 0 &&
            fwrite(detail::lines,1,detail::used,f) == detail::used;
        if(fclose(f)||!sent||rename("info.part","info"))return 3;
        for(;;) {
            usleep(35000);
            FILE* cmd=fopen("command","r");
            if(!cmd)continue;
            char buf[96]={};
            bool ok=fgets(buf,sizeof buf,cmd)!=nullptr;
            fclose(cmd);
            if(!ok||!strchr(buf,'\n'))continue;
            int x,y;
            unsigned next;
            unsigned long key;
            if(sscanf(buf,"STOP %lu",&key)==1&&key==id)return 0;
            if(sscanf(buf,"TAP %lu %u %d %d",&key,&next,&x,&y)==4&&key==id&&next==seq+1&&
               x>=0&&x<width&&y>=0&&y<height) {
                if(!tap(x,y))return 0;
                seq=next;
                break;
            }
        }
    }
}
}
