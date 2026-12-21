import type {Rect} from './geometry.ts'
import {box,braking,cabTime,carDigits,displayHeight,generalPage,powering,rect,text,type CabState} from './tgis.ts'
import {expressSpeed} from './cab-speed.ts'

// AREX 223. The left and right TCMS pages flank a smaller, hard-key DMI.
// Reuse the entire 1024×340 cab strip of the existing display texture.
const widths=[340,344,340]
const offsets=[0,340,684]
export const airportScreens:Rect[]=widths.map((w,i)=>[(offsets[i]+2)/1152,2/displayHeight,(w-4)/1152,336/displayHeight])
type Ctx=CanvasRenderingContext2D

/** The bar page of the right monitor, filmed on the delivery run (PnVALjQA0xU,
 * 01:58). Its header is the one of the general page. */
function brakePage(p:Ctx,s:CabState){
  const back='#1b1c1e',cyan='#53b9c4',green='#8fc93a',yellow='#f4ee57',white='#f2f5f5',n=s.train.count
  rect(p,0,0,512,340,back)
  for(const [x,w] of [[0,80],[80,132],[212,146],[358,154]])box(p,x,1,w,46,cyan,back)
  text(p,s.ato?'자동':'수동',40,25,25,white,72)
  text(p,'시각:',84,15,13,white,40,'left');text(p,s.now===undefined?'':cabTime(s.now),208,15,14,white,86,'right')
  text(p,'열차번호:',84,34,13,white,60,'left');text(p,s.number,208,34,14,yellow,70,'right')
  text(p,'역행:',218,15,13,white,50,'left');text(p,powering(s.notch)+' %',352,15,14,white,70,'right')
  text(p,'제동:',218,34,13,white,50,'left');text(p,braking(s.notch)+' %',352,34,14,white,70,'right')
  text(p,Math.round(s.speed)+' km/h',435,25,22,white,144)
  text(p,'제동상태',6,57,11,white,120,'left')
  const x=96,dx=396/n
  p.fillStyle='#f0f3f3';p.beginPath();p.roundRect(x,64,n*dx,20,[9,9,0,0]);p.fill()
  carDigits(s.train).forEach((name,i)=>{
    const u=x+i*dx,car=s.brakes?.cars[i],mid=u+dx/2
    if(i)rect(p,u,64,1,20,'#1c1e22')
    text(p,name,mid,75,15,'#16181c',dx-3)
    for(const [y,h,value,full,color] of [[98,66,car?.mr??900,1000,yellow],[188,56,car?.bc??0,500,green]] as const){
      rect(p,mid-14,y,28,h,'#3a3d42');rect(p,mid-14,y+h,28,-h*Math.min(1,value/full),color)
      text(p,String(Math.round(value)),mid,y+h+11,14,white,dx-3)
    }
    text(p,car?.motor?Math.round(car.regen*100)+' %':'-',mid,270,14,car?.regen?green:white,dx-3)
  })
  for(const [name,y] of [['MR',120],['BC',208],['회생제동',270]] as const)text(p,name,86,y,14,white,80,'right')
  text(p,'(kPa)',86,137,11,white,60,'right');text(p,'(kPa)',86,225,11,white,60,'right')
  rect(p,0,281,512,20,'#a4c93a');text(p,(s.stopped?'정차역  ':'다음역  ')+s.next,256,292,14,'#20260f',490)
  ;[[0,'고장정보'],[70,'상태정보'],[140,'출고전검사'],[210,'검수모드'],[372,'고압/제동'],[442,'서비스기기']].forEach(([u,name])=>{
    box(p,u as number,303,69,35,'#9fbcf0','#3b62b8');text(p,name as string,u as number+34.5,321,12.5,white,65)
  })
}

/** Both monitors keep the shape of a 4:3 screen in their narrower part. */
export function airportDisplay(p:Ctx,s:CabState&{remaining:number}){
  widths.forEach((w,i)=>{
    p.save()
    p.beginPath();p.rect(offsets[i],0,w,340);p.clip()
    p.translate(offsets[i],0)
    if(i===1)expressSpeed(p,{...s,squash:.8},w,120)
    else{
      p.scale(w/512,1)
      if(i)brakePage(p,s)
      else generalPage(p,s,true)
    }
    p.restore()
  })
}
