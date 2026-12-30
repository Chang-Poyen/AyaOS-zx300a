#pragma once
#include "../sdk/aya.hpp"
#include <cmath>
#include <initializer_list>
#ifdef WITH_SDL
#define SDL_MAIN_HANDLED
#include <SDL.h>
static SDL_Surface* surface;
static void rect(int x,int y,int w,int h,unsigned c){
    SDL_Rect r{x,y,w,h};
    SDL_FillRect(surface,&r,c);
}
static bool save(const char* path) { return SDL_SaveBMP(surface,path)==0; }
#else
static unsigned char image[54+480*598*3];
static void rect(int x,int y,int w,int h,unsigned c){
    for(int j=y;j<y+h;++j)for(int i=x;i<x+w;++i) {
        if(i<0||i>=480||j<0||j>=598)continue;
        auto p=image+54+((597-j)*480+i)*3;
        p[0]=c; p[1]=c>>8; p[2]=c>>16;
    }
}
static bool save(const char* path){
    image[0]='B';image[1]='M';
    auto put=[](int i,uint32_t v){memcpy(image+i,&v,4);};
    put(2,sizeof image);put(10,54);put(14,40);put(18,480);put(22,598);put(26,1+(24<<16));
    FILE* f=fopen(path,"wb");if(!f)return false;
    auto n=fwrite(image,1,sizeof image,f);
    return fclose(f)==0&&n==sizeof image;
}
#endif
static void disk(int x,int y,int r,unsigned c) {
    for(int dy=-r;dy<=r;++dy){
        int span=int(std::sqrt(r*r-dy*dy));
        rect(x-span,y+dy,2*span+1,1,c);
    }
}
static void roundbox(int x, int y, int w, int h, int rad, unsigned c) {
    rect(x + rad, y, w - 2 * rad, h, c);
    rect(x, y + rad, w, h - 2 * rad, c);
    for (int u : {x + rad, x + w - 1 - rad})
        for (int v : {y + rad, y + h - 1 - rad})
            disk(u, v, rad, c);
}
// Five columns per glyph. Artwork and type are rendered directly by SDL.
static const char alphabet[] = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ+-/. ";
static const uint8_t glyph[][7] = {
    {14, 17, 19, 21, 25, 17, 14}, {4, 12, 4, 4, 4, 4, 14},      {14, 17, 1, 6, 8, 16, 31},
    {30, 1, 1, 14, 1, 1, 30},     {2, 6, 10, 18, 31, 2, 2},     {31, 16, 16, 30, 1, 1, 30},
    {14, 16, 16, 30, 17, 17, 14}, {31, 1, 2, 4, 8, 8, 8},       {14, 17, 17, 14, 17, 17, 14},
    {14, 17, 17, 15, 1, 1, 14},   {14, 17, 17, 31, 17, 17, 17}, {30, 17, 17, 30, 17, 17, 30},
    {15, 16, 16, 16, 16, 16, 15}, {30, 17, 17, 17, 17, 17, 30}, {31, 16, 16, 30, 16, 16, 31},
    {31, 16, 16, 30, 16, 16, 16}, {15, 16, 16, 23, 17, 17, 15}, {17, 17, 17, 31, 17, 17, 17},
    {14, 4, 4, 4, 4, 4, 14},      {7, 2, 2, 2, 2, 18, 12},      {17, 18, 20, 24, 20, 18, 17},
    {16, 16, 16, 16, 16, 16, 31}, {17, 27, 21, 21, 17, 17, 17}, {17, 17, 25, 21, 19, 17, 17},
    {14, 17, 17, 17, 17, 17, 14}, {30, 17, 17, 30, 16, 16, 16}, {14, 17, 17, 17, 21, 18, 13},
    {30, 17, 17, 30, 20, 18, 17}, {15, 16, 16, 14, 1, 1, 30},   {31, 4, 4, 4, 4, 4, 4},
    {17, 17, 17, 17, 17, 17, 14}, {17, 17, 17, 17, 17, 10, 4},  {17, 17, 17, 21, 21, 27, 17},
    {17, 17, 10, 4, 10, 17, 17},  {17, 17, 10, 4, 4, 4, 4},     {31, 1, 2, 4, 8, 16, 31},
    {0, 4, 4, 31, 4, 4, 0},       {0, 0, 0, 31, 0, 0, 0},       {1, 1, 2, 4, 8, 16, 16},
    {0, 0, 0, 0, 0, 12, 12},      {0, 0, 0, 0, 0, 0, 0}};
static void text(int cx, int y, const char *s, int size, unsigned c, int gap = 1) {
    int x = cx - int(std::strlen(s) * (5 + gap) - gap) * size / 2;
    for (; *s; s++, x += (5 + gap) * size) {
        const char *p = std::strchr(alphabet, *s);
        if (!p)
            continue;
        for (int j = 0; j < 7; j++)
            for (int i = 0; i < 5; i++)
                if (glyph[p - alphabet][j] & (16 >> i))
                    rect(x + i * size, y + j * size, size, size, c);
    }
}
