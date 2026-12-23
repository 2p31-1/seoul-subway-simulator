import type {Batch} from '../geometry.ts'
import {stationFont} from '../koreanSigns.ts'

// Charts on the platforms of Lines 5 and 6: the network map stuck on the fixed
// glass between the doors, and the framed boards on the wall. Read off the
// photographs listed in docs/seoul-platform-form.md. The drawings are our own
// and only follow the general look of the printed sheets.
const write=(p:CanvasRenderingContext2D,t:string,x:number,y:number,size:number,width:number,color:string,align:CanvasTextAlign='left')=>{
  p.fillStyle=color;p.font='600 '+size+'px '+stationFont(false,t)
  p.textAlign=align;p.textBaseline='middle';p.fillText(t,x,y,width)
}
type Track=readonly [color:string,...points:(readonly [number,number])[]]
/** Loose diagram of the lines, on a sheet of 640 by 448. */
const tracks:readonly Track[]=[
  ['#31a354',[238,196],[318,176],[398,176],[430,206],[430,262],[398,292],[262,292],[214,262],[214,216],[238,196]],
  ['#2a4aa0',[30,330],[150,330],[214,268],[284,212],[284,150],[392,150],[470,92],[470,70]],
  ['#e07b30',[96,84],[196,84],[262,150],[336,212],[372,292],[372,330],[470,362]],
  ['#3f9fd0',[330,76],[330,150],[306,212],[306,330],[250,392],[110,392]],
  ['#7f55b0',[34,196],[120,196],[176,240],[250,240],[330,200],[460,200],[520,150],[600,150]],
  ['#7f55b0',[500,170],[540,232],[600,232]],
  ['#b5642c',[150,130],[206,130],[206,176],[270,226],[350,226],[430,160],[520,110]],
  ['#6c7a2c',[540,76],[448,120],[448,330],[330,330],[200,350],[60,350]],
  ['#d8588c',[520,196],[486,262],[486,330],[540,378]],
  ['#b7a04a',[34,236],[176,268],[262,310],[420,310],[560,280]],
  ['#74bfa6',[60,150],[176,176],[300,196],[420,226],[600,196]],
  ['#e0b030',[430,196],[430,330],[400,410],[560,410]]
]
const network=(p:CanvasRenderingContext2D,w:number,h:number)=>{
  p.fillStyle='#f6f7f5';p.fillRect(0,0,w,h);p.fillStyle='#4b5157';p.fillRect(0,0,w,36)
  write(p,'광역전철 노선도',16,19,22,200,'#f6f7f5')
  p.lineJoin='round';p.lineCap='round'
  for(const [color,...points] of tracks){
    p.strokeStyle=color;p.lineWidth=5;p.beginPath()
    for(const [i,[x,y]] of points.entries())if(i)p.lineTo(x,y);else p.moveTo(x,y)
    p.stroke()
    p.lineWidth=1.4
    for(let i=1;i<points.length;i++){
      const [x,y]=points[i-1],[u,v]=points[i],n=Math.max(1,Math.round(Math.hypot(u-x,v-y)/17))
      for(let k=0;k<n;k++){p.beginPath();p.arc(x+(u-x)*k/n,y+(v-y)*k/n,2.6,0,7);p.fillStyle='#fff';p.fill();p.stroke()}
    }
  }
}
const guide=(p:CanvasRenderingContext2D,w:number,h:number)=>{
  p.fillStyle='#9a9ea0';p.fillRect(0,0,w,h);p.fillStyle='#3f4d6b';p.fillRect(0,0,w,82)
  write(p,'종합안내도',w/2-20,42,40,240,'#fff','right');write(p,'Information',w/2,44,24,170,'#dfe4ec')
  for(const [x,wide,tone] of [[10,188,'#dfe6e2'],[206,188,'#eef1f2'],[402,96,'#f4f4ee'],[506,252,'#dbe6d3']] as const){
    p.fillStyle=tone;p.fillRect(x,92,wide,282)
    if(wide<100){
      p.fillStyle='#e9c52f';p.fillRect(x,92,wide,30);p.fillStyle='#7f8486'
      for(let i=0;i<20;i++)p.fillRect(x+8,132+i*12,wide-18-i*7%30,3)
    }else if(x===206){
      // Section through the station.
      for(const [i,c] of ['#c9b283','#a9bccb','#d79a63'].entries()){
        p.fillStyle=c;p.beginPath();p.moveTo(x+26,190+i*52);p.lineTo(x+150,158+i*52);p.lineTo(x+166,178+i*52);p.lineTo(x+42,212+i*52);p.fill()
      }
    }else{
      // Streets around it.
      p.strokeStyle='#fbfbf8'
      for(let i=0;i<7;i++){
        p.lineWidth=i%3?4:11
        p.beginPath();p.moveTo(x,120+i*40);p.lineTo(x+wide,100+i*42);p.stroke()
        p.beginPath();p.moveTo(x+14+i*wide/7,92);p.lineTo(x+4+i*wide/6.6,374);p.stroke()
      }
      if(wide>200){p.fillStyle='#8fc0dd';p.fillRect(x,226,wide,20)}
    }
  }
}
const sos=(p:CanvasRenderingContext2D,w:number,h:number)=>{
  p.fillStyle='#b8201c';p.fillRect(0,0,w,h);p.fillStyle='#f0e28a'
  // Handset over the letters.
  p.save();p.translate(w/2,40);p.rotate(-.7);p.fillRect(-28,-6,56,10)
  for(const x of [-28,14])p.fillRect(x,-6,14,22)
  p.restore();write(p,'SOS',w/2,91,31,110,'#fff','center')
}
// Right half of the photographed screens: a plain safety notice. The left half
// shows train times on the real ones and stays a dark route bar here.
const screen=(p:CanvasRenderingContext2D,w:number,h:number)=>{
  p.fillStyle='#12181d';p.fillRect(0,0,w,h)
  write(p,'승강장 안내',14,26,21,130,'#f0a840');write(p,'Platform',14,52,14,130,'#c8d2d8')
  p.fillStyle='#38474f';p.fillRect(14,88,132,5)
  for(let i=0;i<4;i++){p.fillStyle=i===2?'#f0a840':'#8fa3ad';p.beginPath();p.arc(20+i*40,90,6,0,7);p.fill()}
  p.fillStyle='#e8eef0';p.fillRect(160,8,w-168,h-16);p.fillStyle='#2f6fb0';p.fillRect(160,8,w-168,28)
  write(p,'안전 안내',(152+w)/2,23,17,130,'#fff','center')
  write(p,'안전문에',(152+w)/2,66,22,130,'#26343c','center');write(p,'기대지 마세요',(152+w)/2,98,22,136,'#26343c','center')
}
export type Charts=Readonly<{network:string,guide:string,sos:string,screen:string}>
type Make=(id:string,w:number,h:number,draw:(p:CanvasRenderingContext2D,w:number,h:number)=>void,brightness?:number)=>string
export const platformCharts=(make:Make):Charts=>({network:make('network',640,448,network,.95),guide:make('guide',768,384,guide,.95),sos:make('sos',128,112,sos,1),screen:make('platform-screen',320,144,screen,1)})
const HALF=Math.PI/2
/** Map on the platform side of a fixed pane. */
export function glassChart(b:Batch,charts:Charts,d:number,x:number,s:number,f:number,width:number){
  const w=Math.min(1.16,width)
  b.face(charts.network,d,x+s*.026,f+1.47,w,w*.7,s*HALF)
}
/** Framed board across the colour band. Line 6 hangs the wide board with a
 * dark blue heading, Line 5 a single sheet in a steel frame. */
export function wallChart(b:Batch,charts:Charts,d:number,x:number,s:number,f:number,wide:boolean,bow:(h:number)=>number=()=>0){
  const [w,h]=wide?[2.7,1.35]:[1.55,1.09],y=f+1.6
  // On a leaning wall the frame spans the curve like a chord.
  const [low,high]=[bow(1.6-h/2),bow(1.6+h/2)],lean=Math.atan((high-low)/h),q=x+s*(low+high)/2
  b.box('steel',d,q+s*.035,y,.07,h+.07,w+.07,0xa4a8a9,0,0,-s*lean)
  b.face(wide?charts.guide:charts.network,d,q+s*.074,y,w,h,s*HALF,undefined,lean)
}
/** Red box square to the wall and a yellow telephone under it. */
export function wallPhone(b:Batch,charts:Charts,d:number,x:number,s:number,f:number,bow:(h:number)=>number=()=>0){
  const y=f+2.42,out=x+s*(.2+bow(2.42))
  x+=s*bow(1.4)
  b.box('paint',d,out,y,.36,.32,.09,0xa81e1b)
  for(const o of [-1,1])b.face(charts.sos,d+o*.047,out,y,.34,.3,o<0?0:Math.PI)
  b.box('steel',d,x+s*.02,f+1.4,.04,.5,.3,0x9da1a2)
  b.box('paint',d,x+s*.08,f+1.4,.1,.36,.22,0xe0b81f)
  b.box('rubber',d-.06,x+s*.14,f+1.4,.05,.24,.05,0x1c1e20)
}
/** Litter basket of black bars with a clear bag in each half. */
export function wireBasket(b:Batch,d:number,x:number,f:number){
  const black=0x1b1c1e,w=.42,l=.86,top=f+.86
  for(const o of [-1,1])for(const q of [-1,1])b.box('steel',d+o*l/2,x+q*w/2,f+.43,.03,.86,.03,black)
  for(const y of [f+.12,f+.5,top]){
    for(const q of [-1,1])b.box('steel',d,x+q*w/2,y,.022,.025,l,black)
    for(const o of [-1,0,1])b.box('steel',d+o*l/2,x,y,w,.025,.022,black)
  }
  for(const q of [-1,1])for(let i=1;i<8;i++)if(i!==4)b.box('steel',d-l/2+l*i/8,x+q*w/2,f+.49,.01,.74,.01,black)
  for(const o of [-1,1]){
    for(let i=1;i<4;i++)b.box('steel',d+o*l/2,x-w/2+w*i/4,f+.49,.01,.74,.01,black)
    b.box('base',d+o*l/4,x,f+.42,w-.07,.56,l/2-.07,o<0?0xc3c8c9:0xd3d5d2)
  }
}
/** Red fire cabinet with a pale notice, and an extinguisher on the floor. */
export function wallCabinet(b:Batch,d:number,x:number,s:number,f:number,bow:(h:number)=>number=()=>0){
  const y=f+1.28,q=x+s*bow(1.28)
  b.box('paint',d,q+s*.06,y,.12,.72,.5,0xb02a22)
  b.box('base',d,q+s*.123,y+.12,.006,.3,.36,0xd9d5cb)
  b.box('base',d,q+s*.124,y-.2,.006,.1,.36,0x7d1c17)
  b.box('paint',d+.62,x+s*.16,f+.28,.13,.44,.13,0xb8231c)
  b.box('rubber',d+.62,x+s*.16,f+.54,.05,.08,.09,0x1c1e20)
}
/** Pairs of displays that hang from the ceiling over every second door, turned
 * both ways along the platform and tilted down. `signs` is the phase of the
 * hanging signs, one every 12.4 m, which the displays keep clear of. */
export function hangingDisplays(b:Batch,charts:Charts,doors:readonly number[],edge:number,s:number,f:number,ceiling:number,signs:number){
  const x=edge+s*.62,y=f+2.76,tilt=.22
  for(const [i,door] of doors.entries())if(i%2){
    const near=((door-signs)%12.4+18.6)%12.4-6.2,d=Math.abs(near)<.9?door+(near<0?-1.1:1.1):door
    b.pole('steel',d,x,(y+ceiling)/2,.022,ceiling-y,0x4a4d50)
    for(const o of [-1,1]){
      const yaw=o<0?s*HALF*.42:Math.PI-s*HALF*.42,at=(out:number)=>[d-Math.cos(yaw)*out,x+Math.sin(yaw)*out,y-Math.sin(tilt)*out] as const
      b.box('rubber',...at(.17),1.06,.5,.1,0x1c1e21,yaw,tilt)
      b.box(charts.screen,...at(.224),1,.45,.006,0xffffff,yaw,tilt)
    }
  }
}
