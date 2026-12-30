#pragma once
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <unistd.h>
namespace aya {
constexpr int width=480,height=598;
// Render your first frame at sequence 0. tap returns false to close.
// draw writes a complete 480 x 598 bitmap to the supplied path.
template<class Draw,class Tap> int run(int argc,char**argv,Draw draw,Tap tap) {
    if(argc!=3||strcmp(argv[1],"--session"))return 1;
    char* end=nullptr;
    unsigned long id=strtoul(argv[2],&end,10);
    if(!id||!end||*end)return 1;
    unsigned seq=0;
    for(;;) {
        if(!draw("frame.part")||rename("frame.part","frame.bmp"))return 2;
        FILE* f=fopen("info.part","w");
        if(!f)return 3;
        fprintf(f,"FRAME %lu %u %u\n",id,seq,seq);
        if(fclose(f)||rename("info.part","info"))return 3;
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
