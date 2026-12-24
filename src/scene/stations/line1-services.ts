import type {Batch,ProfilePoint} from '../geometry.ts'
import type {Apron} from '../openStation.ts'

// Line 1 platforms without a finished ceiling: pipes and conduits run along
// the dark slab between the lights and the beams. Which kinds each station has
// is read from photographs, their spacing and diameters are estimates.
type Run=[at:number,radius:number,color:number]
type Plan={
  // Distance from the back of the platform, or from the middle of an island.
  runs:Run[]
  // Ventilation grilles between the conduits.
  grille?:number
}
const grey=0x8d8f8c,pale=0xa9a89f,red=0x9c3b38
const plans:Record<string,Plan>={
  // Cheongnyangni (#4762, #27941): red sprinkler mains on both sides.
  '124':{runs:[[.62,.05,grey],[.86,.028,grey],[1.02,.028,grey],[1.5,.052,red],[1.86,.028,pale],[2.02,.028,pale],[2.45,.075,grey]]},
  // Jegi-dong (#4169, #5237): one round duct among grey conduits.
  '125':{runs:[[.5,.03,grey],[.66,.03,grey],[1.75,.155,0x7e8182],[2.15,.03,grey],[2.3,.03,grey],[2.75,.045,pale]]},
  // Jongno 3-ga (#271): the red main follows the brick wall.
  '130':{runs:[[.36,.055,red],[1.55,.03,grey],[1.7,.03,grey],[1.98,.06,pale],[2.5,.045,grey]],grille:2.28},
  // Jonggak (#62, #4611): the most crowded slab.
  '131':{runs:[[.55,.05,grey],[.72,.028,pale],[.86,.028,pale],[1.42,.045,grey],[1.6,.028,pale],[1.74,.028,pale],[1.9,.06,grey],[2.72,.028,pale],[2.86,.028,pale]],grille:2.3},
  // Seoul Station (#219, #791): two thick pale pipes and thin conduits.
  '133':{runs:[[1.3,.03,grey],[1.46,.03,grey],[2,.07,pale],[2.7,.07,pale],[3.1,.03,grey]]}
}
const planOf=(line:string,code:string)=>line.startsWith('K1')?plans[code]:undefined
/** The slab of these stations is bare, so it has no panel joints. */
export const bareSlab=(line:string,code:string)=>!!planOf(line,code)

/** Pipes under the slab at y, broken where `lengths` leaves room for stairs. */
export function slabServices(b:Batch,code:string,aprons:readonly Apron[],y:number,lengths:(l:number,r:number)=>number[][]){
  const plan=planOf(b.course.line.code,code)
  if(!plan)return
  for(const {left,right,fence} of aprons){
    const mid=(left+right)/2
    const sides=fence?[-fence]:[-1,1],back=fence?fence<0?left:right:mid
    // Stay clear of the header over the doors.
    const limit=(fence?right-left:(right-left)/2)-.62
    for(const s of sides){
      for(const [at,r,color] of plan.runs){
        if(at+r>limit)continue
        const x=back+s*at,h=y+.035-r
        const under:ProfilePoint[]=[[x-r,h+r*.5],[x-r*.72,h-r*.7],[x,h-r],[x+r*.72,h-r*.7],[x+r,h+r*.5]]
        for(const [u,v] of lengths(x-r,x+r))b.sweep('paint',u,v,r<.035?[under[0],under[2],under[4]]:under,color,1,8)
      }
      if(plan.grille&&plan.grille<limit)for(const [u,v] of lengths(back+s*plan.grille-.3,back+s*plan.grille+.3))
        for(let d=u+4.2;d<v-1;d+=11.2){
          b.box('base',d,back+s*plan.grille,y+.01,.9,.07,.42,0x9b978b)
          b.box('rubber',d,back+s*plan.grille,y-.027,.8,.008,.33,0x4a4844)
        }
    }
  }
}
