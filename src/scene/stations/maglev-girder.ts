import {gapAt} from '../way.ts'
import type {Batch} from '../geometry.ts'
import {maglevSwitch} from './maglev-switch.ts'
import {railDecks,railFoot,railPierSite} from '../rail-ground.ts'

/** Airport maglev between stations: a slim box girder under each track, open
 * between them and without parapets, on round piers with a common head. Read
 * from cab frames 55597, 55599, 55601 and 55587 and photo 52922. Depth, pier
 * size and the 25 m pitch are estimates. */
export function maglevViaduct(b:Batch,a:number,z:number){
  const c=b.course,pale=0xb9b8b1,low=-2.02,span=railDecks(c)[0]
  const axes=[()=>0,(d:number)=>gapAt(c,d)]
  for(const axis of axes){
    b.sweep('cement',a,z,[[-1.06,-.56],[-1.06,-.86],[-.8,-1.12],[-.72,low],[.72,low],[.8,-1.12],[1.06,-.86],[1.06,-.56]],pale,1.8,4,axis)
    b.sweep('cement',a,z,[[-1.06,-.56],[-.68,-.56]],0xc3c2bb,1.8,4,axis)
    b.sweep('cement',a,z,[[.68,-.56],[1.06,-.56]],0xc3c2bb,1.8,4,axis)
    for(const d of [a,z])if(d===span?.a||d===span?.z)b.box('cement',d,axis(d),-1.28,1.9,1.44,.12,pale)
  }
  maglevSwitch(b,a,z)
  const centre=(d:number)=>gapAt(c,d)/2,pitch=25
  for(let i=Math.floor((a-13)/pitch);i*pitch<z+13;i++){
    const wide=gapAt(c,i*pitch)>7
    // Where the tracks part, near Terminal 1, each girder has its own pier.
    for(const axis of wide?axes:[centre]){
      const site=railPierSite(c,i*pitch,axis)
      if(!site||site.d<a||site.d>=z)continue
      const {d,posts}=site,x=axis(d),reach=wide?1:centre(d)+1
      const left=Math.min(x-reach,x+posts[0]-.8),right=Math.max(x+reach,x+posts[posts.length-1]+.8)
      b.box('cement',d,(left+right)/2,low-.35,right-left,.7,1.7,pale)
      for(const at of posts){
        const top=low-.7,foot=Math.min(top-.6,railFoot(c,d,x+at,-16,1.4,1.4))
        b.box('cement',d,x+at,top-.25,2.3,.5,1.6,pale)
        b.pole('column',d,x+at,(foot+top)/2,.72,top-foot,0xaeada6)
      }
    }
  }
}
