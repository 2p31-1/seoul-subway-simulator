import {HALF,type Batch,type ProfilePoint} from '../geometry.ts'

// White wall that leans over the platform between painted steel ribs, as on
// the Line 5 platforms of Yeouido. Heights are read off a photograph against
// the name plaque. See docs/seoul-platform-form.md.
const spring=2.12,reach=.85,pitch=1.2,steps=5
export function ribbedWall(b:Batch,a:number,z:number,x:number,s:number,f:number,height:number,rib:number){
  const top=f+height-.01,low=f+spring,arch=(lift:number)=>{
    const points:ProfilePoint[]=[]
    for(let i=0;i<=steps;i++){
      const t=HALF*i/steps
      points.push([x+s*(lift+reach*(1-Math.cos(t))),low+(top-low)*Math.sin(t)-lift*Math.sin(t),1.02-.24*Math.sin(t)])
    }
    return points
  }
  b.sweep('paint',a,z,arch(.03),0xe9e8e4,1,3.2)
  // The rib widens where it leaves the wall.
  const post:ProfilePoint[]=[[x+s*.036,f+.12,.6],[x+s*.036,f+1.2,.9],[x+s*.036,low,1.02]],bow=arch(.036)
  for(let d=a+.6;d<z;d+=pitch){
    b.sweep('paint',d-.045,d+.045,post,rib)
    b.sweep('paint',d-.085,d+.085,bow,rib)
  }
}
