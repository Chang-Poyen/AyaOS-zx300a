"""Draw original 220 by 88 theme masks for AyaOS (normal and pressed)."""
from pathlib import Path
from PIL import Image,ImageDraw
import math,sys
ROOT=Path(__file__).resolve().parents[1]
def make(name,pressed=False):
    n=6
    mask=Image.new('L',(220*n,88*n))
    d=ImageDraw.Draw(mask)
    scale=lambda coords:tuple(round(v*n) for v in coords)
    def box(rect,r=0,c=255): d.rounded_rectangle(scale(rect),r*n,fill=c)
    def path(pts,w=3,c=255):
        points=[scale(p) for p in pts]
        d.line(points,fill=c,width=round(n*w),joint='curve')
        for a,b in pts: d.ellipse(scale([a-w/2,b-w/2,a+w/2,b+w/2]),fill=c)
    def circle(x,y,r,c=255): d.ellipse(scale((x-r,y-r,x+r,y+r)),fill=c)
    def ring(x,y,r,w):circle(x,y,r);circle(x,y,r-w,0)
    if name=='netease':
        for a,b,r in [(20,43,9),(31,37,13),(43,44,8)]:circle(a,b,r)
        box((19,40,44,52),4)
        for a,b,r in [(20,43,6),(31,37,10),(43,44,5)]:circle(a,b,r,0)
        box((19,39,44,49),3,0)
        box((23,47,38,57),0,0);circle(29,53,6);path([(34,53),(34,36),(41,39)],3.5)
    elif name=='orbit':
        ring(31,44,16,3);circle(31,44,6);circle(43,33,7,0);circle(43,33,4)
    elif name=='tempo':
        path([(13,54),(24,26),(36,26),(47,54),(13,54)],3)
        path([(29,50),(44,28)],3);path([(37,35),(42,38)],6);path([(22,45),(29,45)],2)
        box([13,57,47,60],1)
    elif name=='calc':
        box([16,23,45,63],4);box([19,27,42,36],1,0)
        for x in [20,28,36]:
            for y in [40,47,54]:box([x,y,x+5,y+4],.6,0)
    elif name=='palette':
        ring(31,44,19,3)
        for t in range(0,360,60):circle(31+10*math.cos(math.radians(t)),44+10*math.sin(math.radians(t)),3.5)
        circle(31,44,4)
    elif name=='native':
        box((18,31,44,57),3);box((22,35,40,53),1,0);box((26,39,36,49),1)
        for x in (22,31,40):
            for y in (26,56):box((x-1.5,y,x+1.5,y+6),1);box((y-13,x+11.5,y-7,x+14.5),1)
    elif name=='qml':
        path([(23,33),(13,44),(23,55)],4);path([(39,33),(49,44),(39,55)],4);path([(35,29),(27,59)],3)
    else:raise ValueError(name)
    mask=mask.resize((220,88),Image.Resampling.LANCZOS)
    out=Image.new('LA',(220,88),(51 if pressed else 0,255))
    out.paste((255,51) if pressed else (0,0),(0,0,220,88),mask)
    ImageDraw.Draw(out).rounded_rectangle([0,0,219,87],radius=4,outline=(51 if pressed else 0,255))
    return out
def pair(name,folder,base):
    folder.mkdir(parents=True,exist_ok=True)
    for press in [False, True]:
        make(name,press).save(folder/(base+('_pressed' if press else '')+'.png'),optimize=True)
if __name__=='__main__':
    for name in ['netease','orbit','qml','native']: pair(name,ROOT/'service/icons',name)
    for name in ['tempo','calc','palette']: pair(name,ROOT/'examples'/name,'icon')
