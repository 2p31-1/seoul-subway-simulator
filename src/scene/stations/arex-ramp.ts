import {tint,type Shade} from '../geometry.ts'
import type {Shed} from './arex-parts.ts'
import {across} from './arex-parts.ts'
import {ground,panel,type Spot} from './arex-hall-parts.ts'

// Ramp from the airport expressway over Yeongjong station. The plan follows
// OSM 316533258, 316533283 and 316533289. Photos taken beside the platforms
// show green steel girders on hammerhead piers just above the station roofs.
// The levels are estimates that clear the passages of the station.
const line:Spot[]=[[-300,-10.6,-5.6],[-250,-10.6,-3.4],[-200,-10.6,-.2],[-150,-10.7,3.6],[-100,-10.8,7.6],[-60,-11,11],
  [-22,-11,13.6],[-4,-11,14.2],[18,-10,14.5],[39,-9,14.6],[59,-4,14.7],[81,2,14.7],[107,15,14.7],[135,28,14.5],
  [173,53,13.4],[193,69,12.2],[214,91,10.6],[233,118,8.4],[244,138,6.6],[260,173,3.4],[278,225,-1],[296,300,-5.4]]
// The cement texture is brown. Cool it to the grey of the photographs.
const green=0x73a06b,concrete=tint(0xc3cfdf,1.55),road=tint(0x76808c,1.4)
export function yeongjongRamp(s:Shed){
  const half=4.4
  const normal=line.map((_,i)=>{
    const a=line[Math.max(0,i-1)],b=line[Math.min(line.length-1,i+1)],l=Math.hypot(b[0]-a[0],b[1]-a[1])
    return [-(b[1]-a[1])/l,(b[0]-a[0])/l]
  })
  const at=(i:number,u:number,y:number):Spot=>[line[i][0]+normal[i][0]*u,line[i][1]+normal[i][1]*u,line[i][2]+y]
  for(let i=1;i<line.length;i++){
    const strip=(key:string,u:number,y:number,v:number,h:number,color:Shade)=>
      panel(s,key,at(i-1,u,y),at(i,u,y),at(i,v,h),at(i-1,v,h),color,3)
    strip('cement',-half,.32,half,.32,road)
    strip('cement',half,0,-half,0,concrete)
    for(const k of [-1,1]){
      strip('cement',k*half,-.05,k*half,1.15,concrete)
      strip('cement',k*(half-.25),1.15,k*half,1.15,concrete)
      strip('cement',k*(half-.25),.32,k*(half-.25),1.15,concrete)
      for(const y of [1.5,1.85])strip('steel',k*(half-.12),y,k*(half-.12),y+.08,0xb8bdbf)
      // Box girders with a pale lower flange.
      const inner=k*1.1,outer=k*3
      strip('base',outer,0,outer,-1.75,green)
      strip('base',inner,0,inner,-1.75,green)
      strip('base',outer,-1.75,inner,-1.75,0x5f8a58)
    }
  }
  // One pier near every thirty-second metre, away from all the tracks.
  let next=20,run=0
  for(let i=1;i<line.length;i++){
    const a=line[i-1],b=line[i],l=Math.hypot(b[0]-a[0],b[1]-a[1])
    for(;next<run+l;next+=32){
      const w=(next-run)/l,t=a[0]+(b[0]-a[0])*w,q=a[1]+(b[1]-a[1])*w,deck=a[2]+(b[2]-a[2])*w-1.8
      const x=across(s,q),floor=ground(s,t,q)
      if(x>-4.6&&x<s.gap+4.6||deck-floor<2)continue
      s.b.box('cement',s.st.d+t*s.b.course.dir,x,deck-.75,6.4,1.4,1.9,concrete)
      s.b.box('cement',s.st.d+t*s.b.course.dir,x,(deck-1.4+floor-.6)/2,2.1,deck-.8-floor,1.7,concrete)
    }
    run+=l
  }
}
