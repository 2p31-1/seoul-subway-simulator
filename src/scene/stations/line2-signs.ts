import type {Stop} from '../../lines.ts'
import {readings} from '../signReadings.ts'
import {arrow,pill,text,type Panel} from '../station-plaques.ts'

// Boards stand on two posts across the window band. A green strip carries
// the neighbouring stops either side of a white capsule, or of a disc at
// Sindaebang. The next stop is on the left from the platform side.
const extra:Record<string,[string,string]|undefined>={
  '209':undefined,'212':undefined,'211-1':undefined,'211-2':undefined,'210':undefined,'215':undefined,'231':undefined,
  '213':['(광진구청)','(Gwangjin-gu Office)'],
  '214':['(동서울터미널)','(Dongseoul Bus Terminal)'],
  '232':['(원광디지털대)','(Wonkwang Digital Univ.)'],
  '233':['(구로구청)','(Guro-gu Office)']
}
const green='#1b7547',white='#fafaf7',tone='#0f8a4b'
export function elevatedPlaque(stop:Stop):Panel|undefined{
  if(!(stop.code in extra))return
  const disc=stop.code==='231',sub=extra[stop.code]
  const h=disc?512:256,mid=h/2
  return {width:4.9,height:disc?1.225:.6125,px:2048,py:h,paint(p,_,prev,next){
    p.fillStyle='#b5b6ad';p.fillRect(0,mid-51,2048,102)
    p.fillStyle=green;p.fillRect(0,mid-46,2048,92)
    for(const [near,x] of [[next,60],[prev,1408]] as const){
      if(!near)continue
      pill(p,x,mid-27,54,54,27,white)
      text(p,near.code,x+27,mid+1,24,46,green)
      text(p,near.name,x+178,mid,48,220,white)
      text(p,near.en,x+392,mid-17,24,190,white)
      text(p,readings[near.name]??'',x+392,mid+20,18,190,white,500)
    }
    if(next)arrow(p,612,mid,-1,50,white)
    if(disc){
      pill(p,784,16,480,480,240,green);pill(p,806,38,436,436,218,white)
      pill(p,960,62,128,128,64,tone)
      text(p,stop.code,1024,128,62,108,white)
      text(p,stop.name,1024,252,88,330)
      text(p,stop.en,1024,328,46,320)
      text(p,readings[stop.name],1024,384,32,300,'#1c2025',500)
      return
    }
    pill(p,680,6,696,244,122,green);pill(p,704,30,648,196,98,white)
    pill(p,730,64,128,128,64,tone)
    text(p,stop.code,794,130,56,112,white)
    const x=sub?1012:1094
    text(p,stop.name.length===2?stop.name.split('').join('  '):stop.name,x,88,78,sub?270:430)
    text(p,stop.en,x,150,36,sub?270:430)
    if(sub){text(p,sub[0],1244,94,34,186);text(p,sub[1],1244,150,24,186)}
    text(p,readings[stop.name],x+(sub?60:0),194,28,400,'#1c2025',500)
  }}
}
