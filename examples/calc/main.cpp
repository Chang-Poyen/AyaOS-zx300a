#include "../draw.hpp"
static const char keys[]="C/+-789X456=123<0.  ";
static double a;
static char op;
static char value[24]="0";
static bool fresh=true;
static void calculate() {
    double b=atof(value);
    a=op=='+'?a+b:op=='-'?a-b:op=='X'?a*b:op=='/'?a/b:b;
    op=0;
    if(!std::isfinite(a)||fabs(a)>=1e10||(a&&fabs(a)<1e-6)) { a=0;strcpy(value,"ERROR"); }
    else {
        snprintf(value,sizeof(value),"%.6f",a);
        char* p=value+strlen(value)-1;
        while(*p=='0')*p--=0;
        if(*p=='.')*p=0;
    }
    fresh=true;
}
static bool tap(int x,int y) {
    if(y<124)return true;
    int row=(y-124)/93,col=x/120;
    if(row>=5)return true;
    if(row==4&&col>1)return false;
    char k=keys[row*4+col];
    if(k=='C') { a=0; fresh=true;op=0;strcpy(value,"0"); }
    else if(k=='<') {
        if(strlen(value)<2||fresh) strcpy(value,"0");
        else value[strlen(value)-1]=0;
        fresh=false;
    }
    else if(k=='.'||(k>='0'&&k<='9')) {
        if(fresh)strcpy(value,"0");
        fresh=false;
        auto n=strlen(value);
        if(n>=10||(k=='.'&&strchr(value,'.')))return true;
        if(k!='.'&&!strcmp(value,"0"))n=0;
        value[n]=k;value[n+1]=0;
    } else if(strcmp(value,"ERROR")) {
        if(!fresh||!op)calculate();
        if(strcmp(value,"ERROR"))op=k=='='?0:k;
    }
    return true;
}
static bool render(const char* path) {
    unsigned ink=0xf8f6f0,bg=0x161718,gold=0xffce72;
    rect(0,0,480,598,bg);
    // The panel already displays the localized app name above this area.
    if (!aya::labels_supported()) text(87,21,"CALC",3,gold,2);
    char now[]={op,0};
    text(438,21,now,3,gold);
    if (strcmp(value,"ERROR") || !aya::label(16,12,448,96,42,ink,
            aya::tr("Error","错误","錯誤","エラー")))
        text(240,aya::labels_supported()?39:58,value,strlen(value)>11?4:6,ink);
    for(int i=0;i<19;++i) {
        int x=i%4*120+8,y=i/4*93+124;
        bool accent=i==11||i==18;
        roundbox(x,y,i==18?224:104,81,14,accent?gold:i<4||i%4==3?0x49433a:0x2b2e31);
        char s[]={keys[i],0};
        int cx=x+52;
        if(i==11){rect(cx-14,y+31,28,5,bg);rect(cx-14,y+45,28,5,bg);}
        else if(i==0) {
            if (!aya::label(x,y,104,81,22,gold,aya::tr("Clear","清除","清除","クリア")))
                text(cx,y+27,"C",4,gold);
        } else if(i==15) {
            if (!aya::label(x,y,104,81,22,gold,aya::tr("Delete","删除","刪除","削除")))
                text(cx,y+30,"DEL",3,gold);
        } else if(i==18) {
            if (!aya::label(x,y,224,81,25,bg,aya::tr("Exit","退出","離開","終了")))
                text(x+112,y+30,"EXIT",3,bg);
        }
        else text(cx,y+27,s,4,i<4||i%4==3?gold:ink);
    }
    return save(path);
}
int main(int argc,char**argv){return aya::run(argc,argv,render,tap);}
