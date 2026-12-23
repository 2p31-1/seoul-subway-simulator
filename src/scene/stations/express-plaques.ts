import type {Line,Stop} from '../../lines.ts'
import {random,wrapAngle} from '../geometry.ts'
import {stationFont} from '../koreanSigns.ts'
import {readings} from '../signReadings.ts'
import type {Panel} from '../station-plaques.ts'

// Name panels of the Shinbundang line and GTX-A, drawn from the photographs
// listed in docs/seoul-shinbundang-platforms.md and docs/seoul-gtx-platforms.md.
// The backgrounds are new patterns in the observed colours.
type Ctx=CanvasRenderingContext2D
const ink='#1c2025',white='#fafaf7',dim='#8d8f94'
type Align='left'|'center'|'right'
function text(p:Ctx,t:string,x:number,y:number,size:number,w:number,color=ink,weight=600,align:Align='center'){
  p.fillStyle=color;p.font=weight+' '+size+'px '+stationFont(false,t)
  p.textAlign=align;p.textBaseline='middle';p.fillText(t,x,y,w)
}
function arrow(p:Ctx,x:number,y:number,side:number,size:number,color:string){
  p.save();p.translate(x,y);p.scale(side*size/50,size/50);p.fillStyle=color
  p.fill(new Path2D('M-25 -2H17L0 -19L3 -22L25 0L3 22L0 19L17 2H-25Z'));p.restore()
}
function pill(p:Ctx,x:number,y:number,w:number,h:number,r:number,color:string){
  p.fillStyle=color;p.beginPath();p.roundRect(x,y,w,h,r);p.fill()
}
const hanja=(name:string)=>(readings[name]??'').split('   ')[0]
const spaced=(name:string)=>name.length===2?name.split('').join('   '):name
// Institutions named below the station on the panels.
const aside:Record<string,[string,string]>={
  D08:['서초구청','Seocho-gu Office'],D09:['매헌','Maeheon'],D11:['판교테크노밸리','Pangyo Techno Valley'],
  D13:['분당서울대병원','Seoul National University Bundang Hospital'],D18:['아주대','Ajou Univ.'],D19:['경기대','Kyonggi Univ.']
}
const latin=(s:Stop)=>s.en+(aside[s.code]?` (${aside[s.code][1]})`:'')

type Art=[ground:string,tone:string,light:string,board:string,draw:(p:Ctx,w:number,h:number,tone:string,light:string)=>void]
const ring=(p:Ctx,x:number,y:number,r:number,width:number)=>{
  p.lineWidth=width;p.beginPath();p.arc(x,y,r,0,Math.PI*2);p.stroke()
}
const hexagon=(p:Ctx,x:number,y:number,r:number)=>{
  p.beginPath()
  for(let i=0;i<6;i++)p.lineTo(x+r*Math.cos(i*Math.PI/3),y+r*Math.sin(i*Math.PI/3))
  p.closePath()
}
const honeycomb=(w:number,h:number,r:number,paint:(x:number,y:number,k:number)=>void)=>{
  let k=0
  for(let i=0;i*r*1.5<w+r;i++)for(let j=0;j*r*1.732<h+r*2;j++)paint(i*r*1.5,(j+i%2/2)*r*1.732,k++)
}
const trunks=(p:Ctx,w:number,h:number,tone:string,light:string,n:number,seed:number,bend:number)=>{
  const rng=random(seed)
  for(let i=0;i<n;i++){
    const x=w*(i+.5)/n+rng()*30-15
    p.strokeStyle=i%3===1?light:tone;p.lineWidth=7+rng()*11
    p.beginPath();p.moveTo(x,h)
    p.bezierCurveTo(x+bend*(rng()-.5),h*.66,x+bend*(rng()-.5),h*.33,x+bend*(rng()-.5)*.6,0);p.stroke()
    if(i%2)continue
    p.lineWidth*=.55;p.beginPath();p.moveTo(x,h*(.3+rng()*.3));p.quadraticCurveTo(x+bend*.2,h*.2,x+bend*(.2+rng()*.2),0);p.stroke()
  }
}
// Panel, pattern, second pattern colour and name strip. The lit scene deepens
// saturated colours, so strong greens, blues and purples start paler here.
const arts:Record<string,Art>={
  // Leaning purple tiles that widen towards the middle.
  D04:['#a68591','#43378a','#5d4c9b','#2d2768',(p,w,h,tone,light)=>{
    for(let j=0;j*47<h;j++)for(let i=-1;i<9;i++){
      const lean=(j-9)*2.1,x=i*w/7.5+lean,q=w/7.5*(.62+.12*Math.sin(j*.5+i))
      p.fillStyle=(i+j)%3?tone:light
      p.beginPath();p.moveTo(x,j*47+5);p.lineTo(x+q,j*47+1);p.lineTo(x+q-5,j*47+36);p.lineTo(x-7,j*47+39);p.fill()
    }
  }],
  D06:['#4c8791','#1d4c7f','#3b7489','#143c8a',(p,w,h,tone,light)=>{
    const rng=random(906)
    honeycomb(w,h,62,(x,y)=>{
      const k=rng()
      if(k<.62){p.fillStyle=k<.36?tone:light;hexagon(p,x,y,60);p.fill()}
      p.strokeStyle='#7fb0b8';p.lineWidth=1.6;hexagon(p,x,y,62);p.stroke()
    })
  }],
  D08:['#c79d61','#d9ba8b','#b5813f','#a9692b',(p,w,h,tone,light)=>{
    for(const [x,y,r,t] of [[.2,.16,95,9],[.18,.82,120,13],[.74,.9,82,8],[.86,.3,54,5],[.55,.62,150,4]]){
      p.strokeStyle=t===5?light:tone;ring(p,x*w,y*h,r,t)
    }
  }],
  D09:['#96529a','#54285a','#bd62ba','#55155a',(p,w,h,tone)=>{
    // Five grids of squares, two of them fine and faint (photograph 18854):
    // corner, pitch, turn, columns, rows and strength.
    p.fillStyle=tone
    for(const [x,y,q,t,n,m,ink] of [[.56,.143,.029,-.32,10,12,.5],[.4,.195,.0115,.14,10,10,.35],
      [.2,.63,.0125,.72,9,9,.35],[-.03,.712,.029,.12,13,13,.75],[.424,.7,.038,-.28,18,16,1]]){
      const pitch=q*w,side=pitch*.64
      p.save();p.globalAlpha=ink;p.translate(x*w,y*h);p.rotate(t)
      for(let i=0;i<n;i++)for(let j=0;j<m;j++)p.fillRect(i*pitch,j*pitch,side,side)
      p.restore()
    }
  }],
  // Few broad trunks which fork upwards, pale ones over darker ones.
  D10:['#477348','#3a6040','#87a38f','#2a4c2e',(p,w,h,tone,light)=>{
    const rng=random(1010)
    for(const [q,wide,pale] of [[.07,12,0],[.27,13,0],[.45,16,0],[.93,14,0],[.18,10,1],[.62,30,1],[.8,22,1]]){
      const x=q*w,sway=()=>(rng()-.5)*46
      p.strokeStyle=pale?light:tone;p.lineWidth=wide
      p.beginPath();p.moveTo(x,h);p.bezierCurveTo(x+sway(),h*.7,x+sway(),h*.45,x+sway()*.6,h*.3);p.lineTo(x+sway(),0);p.stroke()
      p.lineWidth=wide*.55
      p.beginPath();p.moveTo(x+sway()*.3,h*.36);p.quadraticCurveTo(x+(rng()<.5?-1:1)*w*.06,h*.2,x+(rng()<.5?-1:1)*w*.1,0);p.stroke()
    }
  }],
  D11:['#1240d0','#6f9df2','#2c60ea','#111c66',(p,w,h,tone,light)=>{
    for(const [x,y,n] of [[.12,.9,5],[.86,.78,5],[.6,.12,3],[.88,.36,4],[.2,.38,3],[.42,.95,3]])
      for(let i=1;i<=n;i++){p.strokeStyle=i%2?tone:light;ring(p,x*w,y*h,i*24,i%2?4:9)}
  }],
  D12:['#94699f','#704b88','#ad89b8','#3a2144',(p,w,h,tone,light)=>trunks(p,w,h,tone,light,8,1212,240)],
  D13:['#b3752c','#93601f','#c98d45','#7f2f20',(p,w,h,tone)=>{
    p.strokeStyle=tone
    honeycomb(w,h,58,(x,y)=>{p.lineWidth=4;hexagon(p,x,y,52);p.stroke()})
  }],
  D14:['#79a06f','#5f6b3a','#6a8f61','#43643f',(p,w,h,tone)=>{
    p.strokeStyle=tone;p.lineWidth=7
    for(let i=0;i<8;i++)for(const s of [-1,1]){
      p.beginPath()
      for(let y=0;y<=h;y+=12)p.lineTo((i+.5)*w/7+s*w/28*Math.sin(y/h*Math.PI*9),y)
      p.stroke()
    }
  }],
  D15:['#3b7397','#5c94b0','#33698a','#23508a',(p,w,h,tone,light)=>{
    for(let i=0;i<9;i++){
      p.strokeStyle=i%2?tone:light;p.lineWidth=3+i%3*5
      p.beginPath();p.moveTo(0,h*(.04+i*.13));p.lineTo(w,h*(i*.13-.09+(i%2)*.05));p.stroke()
    }
  }],
  D16:['#a45f2c','#efe2d0','#c08a5c','#8d6138',(p,w,h,tone)=>{
    const s=w/4
    for(let j=0;j*s<h;j++)for(let i=0;i<4;i++){
      const x=(i+.5)*s,y=(j+.5)*s
      p.fillStyle=(i+j)%2?tone:'#a45f2c'
      for(let k=0;k<4;k++){
        const t=k*Math.PI/2
        p.beginPath();p.moveTo(x+5*Math.cos(t+.785),y+5*Math.sin(t+.785))
        p.lineTo(x+s*.66*Math.cos(t+.42),y+s*.66*Math.sin(t+.42));p.lineTo(x+s*.66*Math.cos(t+1.15),y+s*.66*Math.sin(t+1.15));p.fill()
      }
      p.strokeStyle='#8a4c20';p.lineWidth=2;p.strokeRect(i*s,j*s,s,s)
    }
  }],
  D17:['#4aa58e','#27796a','#a9cfbb','#155d4d',(p,w,h,tone,light)=>{
    const s=w/4
    for(let j=0;j*s<h+s;j++)for(let i=0;i<5;i++)for(const r of [.43,.29,.15]){
      p.strokeStyle=(i*2+j)%5===0?light:tone;ring(p,(i+.4)*s,(j+.3)*s,s*r,8)
    }
  }],
  D18:['#36405f','#4d5a82','#7c7f9c','#2a3b60',(p,w,h,tone,light)=>{
    const rng=random(918)
    for(let j=0;j*64<h;j++)for(let i=0;i<14;i++){
      p.fillStyle=rng()<.28?light:tone;p.globalAlpha=.35+rng()*.6
      p.fillRect(i*w/14+3,j*64+3,w/14-6,58)
    }
    p.globalAlpha=1
  }]
}
const plain=0xe9e9e6

/** 2011: a glass panel two sheets wide with the name on a dark strip and the
 * neighbours printed on the enamel beside it. */
function wide(stop:Stop,[ground,tone,light,board,draw]:Art):Panel{
  return {width:4.1,height:3.04,px:1500,py:1112,paint(p,side,prev,next){
    p.fillStyle='#e9e9e6';p.fillRect(0,0,1500,1112)
    p.fillStyle='#8d8e90';for(let i=1;i<5;i++)p.fillRect(0,1112-i*227,1500,3)
    p.save();p.translate(375,0);p.beginPath();p.rect(0,0,750,1112);p.clip()
    p.fillStyle=ground;p.fillRect(0,0,750,1112);draw(p,750,1112,tone,light);p.restore()
    p.fillStyle=board;p.fillRect(375,468,750,172)
    p.fillStyle='#c42332';p.fillRect(375,640,750,19)
    p.fillStyle='#c9cbcc'
    for(const x of [396,750,1104])for(const y of [21,446,680,1090]){p.beginPath();p.arc(x,y,5,0,Math.PI*2);p.fill()}
    const note=aside[stop.code]
    text(p,stop.code,424,520,30,60,white,500)
    text(p,spaced(stop.name)+(note?` (${note[0]})`:''),470,538,note?54:66,630,white,600,'left')
    text(p,latin(stop),470,598,26,400,white,500,'left')
    text(p,hanja(stop.name),1100,598,24,200,white,500,'right')
    for(const [station,o] of [[prev,-side],[next,side]] as const){
      if(!station)continue
      const x=750+o*556,c=station===next?ink:'#83868a',about=aside[station.code]
      text(p,station.code,x-112,524,18,40,c,500)
      text(p,station.name+(about?` (${about[0]})`:''),x-84,530,34,190,c,600,'left')
      text(p,latin(station),x-84,565,17,200,c,500,'left')
      text(p,hanja(station.name),x-84,589,15,150,c,500,'left')
      if(station===next)arrow(p,x+o*142,530,o,44,c)
    }
  }}
}

/** 2016 and 2022: one sheet of glass with a square board holding both neighbours. */
function narrow(stop:Stop,[ground,tone,light,board,draw]:Art):Panel{
  return {width:1.22,height:3.04,px:448,py:1116,paint(p,side,prev,next){
    p.save();p.beginPath();p.rect(0,0,448,1116);p.clip()
    p.fillStyle=ground;p.fillRect(0,0,448,1116);draw(p,448,1116,tone,light);p.restore()
    p.fillStyle=board;p.fillRect(0,318,448,372)
    p.fillStyle='#a52430';p.fillRect(0,690,448,14)
    p.fillStyle='#c9cbcc'
    for(const x of [22,426])for(const y of [22,296,340,668,726,1094]){p.beginPath();p.arc(x,y,5,0,Math.PI*2);p.fill()}
    const note=aside[stop.code]
    text(p,stop.code,34,356,29,70,'#c3c8d2',500,'left')
    text(p,spaced(stop.name),224,note?410:428,note?62:70,390,white,700)
    if(note)text(p,`(${note[0]})`,224,461,30,330,white)
    text(p,latin(stop)+(note?'':'   '+hanja(stop.name)),224,500,26,400,white,500)
    if(note)text(p,hanja(stop.name),224,527,20,240,white,500)
    p.fillStyle='#ffffff80';p.fillRect(223,556,2,104)
    for(const [station,o] of [[prev,-side],[next,side]] as const){
      if(!station)continue
      const x=224+o*110,c=station===next?white:'#ffffff70'
      text(p,station.name,x,582,38,190,c)
      text(p,station.en,x,618,19,190,c,500)
      text(p,hanja(station.name),x,645,17,170,c,500)
    }
  }}
}

/** Northern GTX-A: a speech balloon over a dark board with both neighbours. */
function balloon(stop:Stop):Panel{
  return {width:3.3,height:1.21,px:1310,py:480,paint(p,side,prev,next){
    pill(p,0,26,1310,325,15,'#3a3c41')
    for(const [station,o] of [[prev,-side],[next,side]] as const){
      if(!station)continue
      const x=662+o*471,c=station===next?white:dim
      pill(p,x-41,104,82,32,5,c)
      text(p,station.code,x,121,23,71,'#3a3c41')
      text(p,station.name,x,183,52,170,c)
      text(p,station.en,x,228,21,179,c,500)
      text(p,readings[station.name]??'',x,254,17,181,c,500)
      if(station===next)arrow(p,x+o*121,181,o,64,white)
    }
    p.fillStyle=white;p.strokeStyle='#8a4a80';p.lineWidth=13;p.lineJoin='round'
    const bubble=new Path2D('M388 10H939Q958 10 958 30V456L864 363H388Q368 363 368 343V30Q368 10 388 10Z')
    p.fill(bubble);p.stroke(bubble)
    pill(p,600,45,126,50,9,ink)
    text(p,stop.code,663,71,37,104,white)
    text(p,stop.name.length===2?stop.name.split('').join(' '):stop.name,663,167,91,430)
    text(p,stop.en,663,248,35,360,ink,500)
    text(p,readings[stop.name]??'',663,296,27,400,ink,500)
  }}
}

/** Southern GTX-A: a white capsule in a purple ring between dark wings. */
function capsule(stop:Stop):Panel{
  return {width:3.6,height:.56,px:1600,py:248,paint(p,side,prev,next){
    pill(p,0,41,1600,166,83,'#40434a')
    pill(p,392,0,816,248,124,'#8d4a83')
    pill(p,414,22,772,204,102,'#efeeec')
    p.fillStyle='#8f3f6f';p.beginPath();p.arc(507,124,62,0,Math.PI*2);p.fill()
    text(p,stop.code,507,126,42,104,white)
    text(p,stop.name.split('').join(' '),820,105,82,440)
    text(p,stop.en,820,176,36,420,ink,500)
    for(const [station,o] of [[prev,-side],[next,side]] as const){
      if(!station)continue
      const x=800+o*598,c=station===next?white:dim
      p.fillStyle=c;p.beginPath();p.arc(x-88,108,27,0,Math.PI*2);p.fill()
      text(p,station.code,x-88,109,17,46,'#40434a')
      text(p,station.name,x+10,108,48,130,c)
      text(p,station.en,x+10,152,22,150,c,500)
      if(station===next)arrow(p,x+o*132,120,o,54,white)
    }
  }}
}

/** Suin–Bundang in amber and Gyeonggang in blue: a capsule with wings for the neighbouring stops.
 * The institutions some boards add in brackets are left out. */
function railCapsule(stop:Stop,blue:boolean,wings=true):Panel{
  const tone=blue?'#22459b':'#eaa623'
  return {width:3.6,height:.525,px:1536,py:224,paint(p,side,prev,next){
    if(wings)for(const [station,o] of [[prev,-side],[next,side]] as const){
      if(!station)continue
      p.save();p.translate(768,112);p.scale(o,1);p.fillStyle=tone
      p.fill(new Path2D('M417 -76H690A76 76 0 0 1 690 76H417Q478 0 417 -76Z'));p.restore()
      const x=768+o*570,c=station===next?blue?white:ink:blue?'#aebbdc':'#fff1cf'
      text(p,station.code,x,68,24,94,c,500)
      text(p,station.name,x,110,44,190,c,700)
      text(p,station.en,x,150,20,180,c,500)
    }
    pill(p,335,4,866,216,108,tone);pill(p,358,27,820,170,85,white)
    pill(p,382,47,130,130,65,tone)
    text(p,stop.code,447,115,52,118,blue?white:ink,600)
    if(!wings){
      // Name above, romanised name and hanja side by side below it.
      text(p,spaced(stop.name),820,88,84,420,ink,700)
      text(p,stop.en,760,158,46,250,ink,600);text(p,hanja(stop.name),975,158,42,170,ink,500)
      return
    }
    const long=stop.name.length>3
    text(p,spaced(stop.name),long?690:670,112,long?84:92,long?330:270,ink,700)
    text(p,stop.en,1006,84,50,290,ink,600)
    text(p,hanja(stop.name),1006,146,42,260,ink,500)
  }}
}

/** Seolleung, Hanti, Guryong, Gaepo-dong and Daemosan: a capsule on the amber
 * course, which itself carries the neighbours in the same row. */
const onCourse=new Set(['K215','K216','K218','K219','K220'])
function courseCapsule(stop:Stop):Panel{
  const tone='#eaa623'
  return {width:6,height:.6,px:2048,py:205,paint(p,side,prev,next){
    p.fillStyle=tone;p.fillRect(0,41,2048,123)
    for(const [station,x] of [[prev,1024-side*715],[next,1024+side*660]] as const){
      if(!station)continue
      p.fillStyle=white;p.beginPath();p.arc(x-190,102,46,0,Math.PI*2);p.fill()
      text(p,station.code,x-190,104,34,84,ink,600)
      text(p,spaced(station.name),x-20,102,72,220,ink,700)
      text(p,station.en,x+165,84,28,140,ink,500);text(p,hanja(station.name),x+165,120,28,130,ink,500)
      if(station===next)arrow(p,side>0?x+300:x-285,102,side,74,ink)
    }
    pill(p,624,0,800,205,102,tone);pill(p,646,22,756,161,80,white)
    pill(p,668,40,125,125,62,tone)
    text(p,stop.code,730,104,50,112,ink,600)
    const long=stop.name.length>3
    text(p,spaced(stop.name),long?985:965,103,long?84:92,long?350:270,ink,700)
    text(p,stop.en,1262,78,long?38:46,220,ink,500);text(p,hanja(stop.name),1262,132,40,200,ink,500)
  }}
}

/** Upright plates of the Suin–Bundang line: number and name above, the
 * neighbours below. They hang on the island columns of Dogok, Bokjeong, Ori
 * and Mangpo and on the walls from Gosaek and at the Incheon end. */
const uprights:Record<string,[ground:string,frame:string,badge:string,rule:string]>={
  amber:['#f2b41d','#eeb01c',white,ink],navy:['#f2b41d','#1d2657',white,'#1d2657'],
  white:[white,'#e6a91f','#dc9a22',ink],arrow:[white,'#e6a91f','#e0a025','#e6a91f'],
  // The yellow plates with the numbers of before 2020 are gone at this end.
  orange:[white,'#e08a3c','#e0843a',white]
}
const uprightKind:Record<string,string>={K217:'navy',K241:'amber',K222:'white',K232:'white',K246:'arrow',K247:'arrow',K269:'orange',K270:'orange',K271:'orange'}
export function islandPlate(stop:Stop):Panel|undefined{
  const kind=uprightKind[stop.code]
  if(!kind)return
  const [ground,frame,disc,rule]=uprights[kind]!,single=kind==='arrow'||kind==='orange'
  return {width:.86,height:1.16,px:480,py:648,paint(p,side,prev,next){
    p.fillStyle=frame;p.fillRect(0,0,480,648);p.fillStyle=ground;p.fillRect(14,14,452,620)
    const badge=(code:string,x:number,y:number,r:number,c=ink)=>{
      p.beginPath();p.arc(x,y,r,0,Math.PI*2)
      p.fillStyle=disc;p.fill()
      text(p,code,x,y+1,r*.72,r*1.7,c,600)
    }
    badge(stop.code,240,88,58)
    text(p,stop.name.length===2?stop.name.split('').join('  '):stop.name,240,206,100,380,ink,700)
    text(p,stop.en,240,290,52,380,ink,600);text(p,hanja(stop.name),240,348,38,240,ink,500)
    p.fillStyle=rule;p.fillRect(14,384,452,single?10:4)
    if(!single)p.fillRect(238,384,4,250)
    for(const [station,o] of [[prev,-side],[next,side]] as const){
      if(!station)continue
      const x=240+o*(single?142:113),c=station===next?ink:'#a58c5c',w=single?150:200
      badge(station.code,x,436,34,c)
      text(p,station.name.length===2?station.name.split('').join(' '):station.name,x,510,56,w,c,700)
      text(p,station.en,x,564,27,w,c,500);text(p,hanja(station.name),x,602,25,w*.75,c,500)
      if(station===next)single?arrow(p,240,490,side,84,ink):arrow(p,x+o*72,436,o,46,ink)
    }
  }}
}

// Bundang stations of 1994 with a tiled wall. The capsule has no wings where
// the amber course above it names the neighbours. Seohyeon's course is blank.
const lettered:Record<string,boolean>={K221:false,K223:false,K226:false,K229:true,K230:false,K231:false}
/** Capsule with the lettered course 1.1 m above it, as one picture. */
function underCourse(stop:Stop,wings:boolean):Panel{
  const plate=railCapsule(stop,false,wings),low=443
  return {...plate,height:1.5625,py:667,lift:.519,paint(p,side,prev,next){
    p.fillStyle='#e2b422';p.fillRect(0,0,1536,171)
    for(const [station,x,size] of [[prev,768-side*510,60],[stop,690,86],[next,768+side*390,60]] as const){
      if(!station)continue
      p.fillStyle=white;p.beginPath();p.arc(x-size*2,86,size*.62,0,Math.PI*2);p.fill()
      text(p,station.code,x-size*2,87,size*.42,size*1.1,ink,600)
      text(p,spaced(station.name),x,88,size,size*2.7,ink,700)
      text(p,station.en,x+size*2.35,72,size*.4,size*1.9,ink,500)
      text(p,hanja(station.name),x+size*2.35,106,size*.36,size*1.9,ink,500)
    }
    if(next)arrow(p,768+side*690,88,side,84,ink)
    p.save();p.translate(0,low);plate.paint(p,side,prev,next);p.restore()
  }}
}

/** Blue strip bent round the canopy posts of Gonjiam and Yeoju: the name one
 * letter under another and the English below. */
export const stripWraps=(code:string)=>code==='K415'||code==='K420'
export const strip={r:.169,height:.9}
export function postStrip(stop:Stop):Panel|undefined{
  if(!stripWraps(stop.code))return
  const px=256,width=strip.r*wrapAngle,py=Math.round(px*strip.height/width)
  return {width,height:strip.height,px,py,paint(p){
    p.fillStyle='#1c4fa8';p.fillRect(0,0,px,py)
    const letters=[...stop.name],step=130,top=py*.45-(letters.length-1)*step/2
    letters.forEach((letter,i)=>text(p,letter,px/2,top+i*step,118,200,white,600))
    text(p,stop.en,px/2,py*.8,46,220,white,500)
  }}
}

/** Undefined at Nonhyeon, whose wall panel no photograph shows, and at
 * Gangnam, Seoul Station and Gwanggyo, which have their own boards. */
export function expressPlaque(line:Line,stop:Stop):Panel|undefined{
  const art=line.code==='Kg'?arts[stop.code]:undefined
  if(art)return {...(Number(stop.code.slice(1))>=8&&Number(stop.code.slice(1))<=12?wide:narrow)(stop,art),panels:[.62,4,plain]}
  if(line.code==='Kd'&&stop.code in lettered)return underCourse(stop,lettered[stop.code]!)
  if(line.code==='Kd'&&onCourse.has(stop.code))return courseCapsule(stop)
  if(line.code==='Kd')return stop.code<'K248'||stop.code>'K268'?railCapsule(stop,false,stop.code!=='K228'):undefined
  if(line.code==='Kh')return ['K409','K410','K411','K414'].includes(stop.code)?railCapsule(stop,true):undefined
  if(!line.code.startsWith('Ko')||stop.code==='X106')return
  return stop.code<'X106'?balloon(stop):capsule(stop)
}
