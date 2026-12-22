import type {Line,Stop} from '../../lines.ts'
import type {Platform} from '../../course.ts'
import {arrow,ink,pill,text,white,type Ctx,type Panel} from '../station-plaques.ts'
import {readings} from '../signReadings.ts'

// Wall name boards of the lines 3 and 4 underground platforms. Seoul Metro
// lays a coloured strip along the whole wall and sets a white capsule over
// it. KORAIL hangs the capsule alone, with its strip under the ceiling.
// Sizes follow the 0.2 m tiles in the photographs of 325, 428 and 440.
const metro:Record<string,[from:number,to:number,not:string[]]>={
  // 339 has a high strip, 413 a framed board and 421 a renewed wall.
  K3:[320,352,['335','339']],K4:[414,434,['421','431']]
}
const rail:Record<string,string[]>={
  K3:['310','312','313','315'],K4:['436','437','438','439','440','441','442']
}
const tones:Record<string,[string,number]>={K3:['#ea7a35',0xea7a35],K4:['#2f94cf',0x2f94cf]}

export function linePlaque(line:Line,st:Platform):Panel|undefined{
  const {code}=st.stop,range=metro[line.code],tone=tones[line.code]
  if(!range||st.outside)return
  const [css,hex]=tone,strip=+code>=range[0]&&+code<=range[1]&&!range[2].includes(code)
  if(!strip&&!rail[line.code].includes(code))return
  const w=strip?2048:1024
  return {width:strip?4.16:2.08,height:.52,px:w,py:256,enamel:true,
    bands:[[strip?2.49:3.63,strip?.24:.26,hex]],
    paint(p:Ctx,side:number,prev?:Stop,next?:Stop){
      if(strip){
        p.fillStyle=css;p.fillRect(0,69,w,118)
        for(const [stop,o] of [[prev,-side],[next,side]] as const){
          if(!stop)continue
          const x=1024+o*782,tint=stop===next?white:'#f6dcc9'
          pill(p,x-190,98,60,60,30,white)
          text(p,stop.code,x-160,129,28,52,css)
          text(p,stop.name,x-44,129,48,158,tint)
          text(p,stop.en,x+116,110,25,146,tint)
          text(p,readings[stop.name]??'',x+116,146,19,146,tint,500)
        }
        if(next)arrow(p,1024+side*545,128,side,46,white)
      }
      p.save();p.translate((w-1024)/2,0)
      pill(p,2,2,1020,252,126,css)
      pill(p,25,25,974,206,103,'#f1f1ef')
      pill(p,52,60,136,136,68,css)
      text(p,code,120,130,60,116,line.code==='K3'?ink:white)
      text(p,st.stop.name.length>4?st.stop.name:st.stop.name.split('').join('  '),568,86,86,640)
      text(p,st.stop.en,568,152,37,640)
      text(p,readings[st.stop.name]??'',568,202,31,600,ink,500)
      p.restore()
    }}
}
