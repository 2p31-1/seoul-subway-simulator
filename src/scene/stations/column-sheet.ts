import type {Line,Stop} from '../../lines.ts'
import type {Platform} from '../../course.ts'
import {arrow,pill,text,type Ctx,type Panel} from '../station-plaques.ts'
import {readings} from '../signReadings.ts'
import {linePlaque} from './line-plaques.ts'

// Name sheets bent round the wide columns of lines 3 and 4. Between 2018 and
// 2023 the Seoul Metro stations changed to sheets with a dotted route, where the
// arrow stands beyond the next stop. The KORAIL section past Jichuk kept a
// divided sheet with one arrow between the neighbours.
// Photographs in docs/seoul-line34-platforms.md.
const tones:Record<string,string>={K3:'#e2703a',K4:'#2c7fbd'}
const black='#1c2025',grey='#6f7173'

export function columnSheet(line:Line,st:Platform):Panel|undefined{
  const {code}=st.stop,tone=tones[line.code]
  // The Gwacheon and Ansan lines carry blue KORAIL sheets.
  if(!tone||st.outside||line.code==='K4'&&+code>434)return
  // Anguk: the pale framed board of the walls lies flat on the square columns.
  if(line.code==='K3'&&code==='328'){
    const board=linePlaque(line,st)
    return board&&{...board,width:1.18,height:1.18*board.height/board.width}
  }
  return {width:.5,height:.667,px:576,py:768,bend:true,paint(p:Ctx,side:number,prev?:Stop,next?:Stop){
    const s=st.stop,route=line.code!=='K3'||+code>318
    const disc=(x:number,y:number,r:number,n:string)=>{
      pill(p,x-r,y-r,2*r,2*r,r,tone);text(p,n,x,y+r*.05,r*1.05,r*1.75,black)
    }
    p.fillStyle=tone;p.fillRect(0,0,576,768)
    p.fillStyle='#f4f4f6';p.fillRect(17,17,542,734)
    disc(288,route?118:112,route?62:74,code)
    // Short names are set wide.
    text(p,[...s.name].join(s.name.length<4?' ':''),288,route?254:268,route?94:104,492,black,700)
    text(p,s.en,288,route?328:360,route?44:56,492,route?black:'#54565a')
    text(p,readings[s.name]??'',288,route?376:416,route?28:34,480,route?black:'#54565a',500)
    p.fillStyle='#3b3d41'
    if(route){
      for(let x=48;x<528;x+=13)p.fillRect(x,476,6,4)
      pill(p,275,465,26,26,13,'#3b3d41');pill(p,280,470,16,16,8,'#f4f4f6')
      if(next)arrow(p,288+side*236,478,side,30,black)
    }else{
      p.fillStyle=tone;p.fillRect(17,460,542,11)
      arrow(p,prev?288:288+side*30,590,side,100,black)
    }
    for(const [stop,o] of [[prev,-side],[next,side]] as const){
      if(!stop)continue
      const x=288+o*(route?128:136),hue=stop===next?black:grey
      if(route){
        pill(p,x-7,471,14,14,7,hue)
        text(p,stop.name,x,550,50,230,hue);text(p,stop.en,x,602,27,220,hue,500)
        text(p,readings[stop.name]??'',x,638,20,210,hue,500)
      }else{
        const at=288+o*170
        disc(at,522,34,stop.code)
        text(p,stop.name,at,600,50,196,hue);text(p,stop.en,at,650,27,196,hue,600)
        text(p,readings[stop.name]??'',at,688,20,190,hue,500)
      }
    }
  }}
}
