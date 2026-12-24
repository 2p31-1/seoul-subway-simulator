import * as T from 'three'
import {random,type Batch} from './geometry.ts'
import {grassTuft} from './verge.ts'

// Byeongjeom depot beside the road to Seodongtan. t-geiZME6lo 261-291 s shows
// long lattice beams over many roads at once, on lattice posts in the gaps,
// and weeds between the rails. Posts and roads were placed on the map tracks;
// the 50 m between the beams and the spans are estimates. World coordinates,
// so that every service sees the same yard:
// [x, z, direction across the yard, posts, roads below], metres from [x, z].
type Portal=readonly [number,number,number,number,readonly number[],readonly number[]]
export const portals:readonly Portal[]=[
  [6001.6,40796.9,-0.2167,0.9762,[8.2,37,62,93.4,116.8,127],[11.9,13.3,17.2,27.9,30.5,34.7,39.3,44.2,46.1,56.7,59.2,64.9,69.1,73.5,77.2,85.3,88.1,89.1,97.8,102.6,106.4,112.5,120.7,123.7]],
  [6049.4,40810.7,-0.3491,0.9371,[15.4,40.8,64.6,88.6,113.8,137.4],[18.7,23.1,27,31.7,37.8,43.9,48.4,52.9,57.5,61.6,67.8,71.6,77.1,81.1,85.6,91.7,97.6,101.9,104.9,111,116.8,118.5,123.9,128.9,133.2,134.5]],
  [6094.5,40831.6,-0.4839,0.8751,[7.4,36,61.2,88.8,112.8,141.8],[10.1,14.5,18.9,24.5,29.6,33.7,38.3,44,50,54.6,59,63.5,67.6,73.4,77.2,82.5,86.6,90.9,96.8,102.5,106.8,110,115.7,121.4,126.1,129.8,135,137.7,138.9]],
  [6137.1,40858,-0.5562,0.831,[8.6,37.2,62.4,94.2,119.6,143.2],[11.2,15.6,20.1,25.6,30.7,35,39.4,45.1,50.9,55.9,60.3,64.7,68.7,74.4,78.2,83.5,87.6,92,97.8,103.3,107.5,111.1,116.7,122.4,127.2,131,136.5,140.3]],
  [6178.4,40886.5,-0.5737,0.819,[7.4,31.6,61.4,93.2,118.4,142.8],[9.9,14.3,19,24.4,29.3,33.9,38.2,43.7,49.5,54.8,59.1,63.6,67.6,73.1,77,82.1,86.3,90.8,96.4,101.8,106.1,110.2,115.5,121.2,126.2,130.2,135.5,139.8]],
  [6219.6,40915.1,-0.5634,0.8262,[15.2,45,69,92.2,117,141.8],[17.7,23,27.8,32.6,36.9,42.2,47.9,53.5,57.9,62.4,66.3,71.6,75.6,80.6,84.9,89.5,95,100.3,104.5,109,114.2,119.9,124.9,129.2,134.6,138.8]],
  [6261.3,40942.6,-0.5328,0.8462,[15,44.6,68.8,92,116.8,141.8],[17.5,22.9,27.5,32.5,36.8,41.9,47.5,53.4,57.9,62.4,66.3,71.4,75.4,80.3,84.6,89.3,94.6,99.8,104.2,109.2,114,119.7,125,129.5,134.7,138.9]],
  [6304.3,40967.9,-0.4796,0.8775,[8.4,32.4,62.8,94.6,119.6,145],[10.7,13.4,15.4,20.1,25.3,29.8,35.1,39.3,44.2,49.8,56.2,60.6,65.1,69,73.9,78,82.8,87.2,92,97.2,102.2,106.5,111.4,116.6,122.6,128.1,132.8,137.8,142.2]],
  [6348.7,40991,-0.4528,0.8916,[6,29.8,58.2,85.6,109,131,151.4],[11.6,13.1,15.8,25.4,34.2,35.2,38.7,40.3,44.9,49.2,54.9,61.5,65.9,70.4,74.4,79.1,83.3,88,92.5,97.3,102.4,106.7,111.2,115.7,127.9,133.9,138.6,143.8,148.1]],
  [6392.8,41014.4,-0.4953,0.8687,[7.4,31.8,53.8,80.8,112.6,135.2,155.8],[15.1,19.9,45.2,50.4,56.1,58.7,62.6,67.9,69.3,74.4,78.6,83.2,87.5,91.7,93.6,98.4,102.4,104.6,109.1,132,138.3,143,148.1,152.5]],
  [6435.3,41040.6,-0.5506,0.8348,[8.2,40,71.8,103.6,125.6,156.8],[15.9,21.1,63.7,68,69.3,75.4,79.7,84.3,88,89.2,93.7,98.9,133.5,139.7,144.3,149.4,153.9]],
  [6476.6,41068.8,-0.5711,0.8209,[8,39.8,61.8,93.6,115.6,146.4,156.8],[15.5,20.9,74.2,77.5,83.3,86.7,133.6,139.1,143.7,149,153.4]],
]
const steel=0xa3a9a4,low=6.75,high=7.65,half=.3

/** Below the beams, where the roads have no masts of their own. */
export function underPortals(x:number,z:number){
  return portals.some(([px,pz,ux,uz,posts])=>{
    const dx=x-px,dz=z-pz,q=dx*ux+dz*uz
    return Math.abs(dx*uz-dz*ux)<31&&q>posts[0]-4&&q<posts[posts.length-1]+4
  })
}

/** Beams whose spans have their middle in this 250 m tile. `level` is the bed
 *  under the rails and `clear` tells whether a post may stand there. */
export function yardPortals(b:Batch,i:number,j:number,level:(x:number,z:number)=>number,clear:(x:number,z:number)=>boolean){
  const mine=(x:number,z:number)=>Math.floor(x/250)===i&&Math.floor(z/250)===j
  for(const [px,pz,ux,uz,posts,lanes] of portals){
    const at=(q:number,o:number,y:number)=>new T.Vector3(px+ux*q-uz*o,y,pz+uz*q+ux*o)
    for(const q of posts){
      const p=at(q,0,0)
      if(!mine(p.x,p.z)||!clear(p.x,p.z))continue
      const y=level(p.x,p.z)
      b.rod('cement',at(q,0,y-.7),at(q,0,y+.45),.45,0x938f84,.9)
      for(const u of [-.24,.24])for(const o of [-half,half])b.rod('base',at(q+u,o,y+.4),at(q+u,o,y+high),.045,steel,.09)
      for(let k=0;k<9;k++){
        const h=y+.5+k*.78,s=k%2?1:-1
        for(const o of [-half,half])b.rod('base',at(q-s*.24,o,h),at(q+s*.24,o,h+.78),.022,steel,.05)
      }
    }
    for(let k=1;k<posts.length;k++){
      const [u,v]=[posts[k-1],posts[k]],m=at((u+v)/2,0,0)
      if(!mine(m.x,m.z))continue
      const y0=level(at(u,0,0).x,at(u,0,0).z),y1=level(at(v,0,0).x,at(v,0,0).z),y=(q:number)=>y0+(y1-y0)*(q-u)/(v-u)
      for(const o of [-half,half])for(const h of [low,high])b.rod('base',at(u,o,y0+h),at(v,o,y1+h),.05,steel,.1)
      const n=Math.max(2,Math.round((v-u)/1.7))
      for(let s=0;s<n;s++){
        const p=u+(v-u)*s/n,q=u+(v-u)*(s+1)/n,[g,h]=s%2?[low,high]:[high,low]
        for(const o of [-half,half])b.rod('base',at(p,o,y(p)+g),at(q,o,y(q)+h),.024,steel,.055)
      }
      for(const q of lanes)if(q>u&&q<v){
        b.rod('rubber',at(q,0,y(q)+6.75),at(q,0,y(q)+6),.06,0x50432f,.12)
        b.rod('steel',at(q,0,y(q)+6),at(q,0,y(q)+5.2),.025,0x484542,.05)
      }
    }
  }
  weeds(b,i,j,level)
}

function weeds(b:Batch,i:number,j:number,level:(x:number,z:number)=>number){
  portals.forEach(([px,pz,ux,uz,posts,lanes],k)=>{
    const rng=random(5120+k)
    for(let n=0;n<40;n++){
      const g=1+Math.floor(rng()*(lanes.length-1)),along=(rng()-.5)*50,off=(rng()-.5)*.9,tall=.35+rng()*.5,tone=rng(),turn=rng()*6
      const q=(lanes[g-1]+lanes[g])/2+off
      if(lanes[g]-lanes[g-1]<4||q<posts[0])continue
      const x=px+ux*q-uz*along,z=pz+uz*q+ux*along
      if(Math.floor(x/250)===i&&Math.floor(z/250)===j)grassTuft(b,x,level(x,z)+.05,z,tall,tone,turn)
    }
  })
}
