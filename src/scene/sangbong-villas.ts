import {type Batch,random} from './geometry.ts'
import {onStreet} from './street-finish.ts'
import {vergeLand} from './verge.ts'

// Low brick houses and walk-up flats close behind the lattice screen short of
// Sangbong, from the window view DRWXtPhUCZU 324-390 s. The map has hardly any
// building here. Kinds follow the order in the view, positions are estimates.
type Place=(u:number,offset:number)=>{d:number,x:number}
type House={u:number,floors:number,along:number,deep:number,color:number,tiles?:boolean,stairs?:boolean}
const brick=0x8d6353,dark=0x5f514b,grey=0xaeb0a9,pale=0xc3c0b3
const houses:House[]=[
  {u:3098,floors:2,along:11,deep:8,color:brick},{u:3112,floors:1,along:10,deep:8,color:dark,tiles:true},
  {u:3127,floors:3,along:11,deep:9,color:dark},{u:3141,floors:1,along:9,deep:8,color:brick,tiles:true},
  {u:3156,floors:2,along:10,deep:8,color:brick},{u:3170,floors:3,along:11,deep:9,color:dark},
  {u:3184,floors:1,along:9,deep:8,color:brick,tiles:true},{u:3199,floors:3,along:11,deep:9,color:grey},
  {u:3215,floors:2,along:10,deep:8,color:brick},{u:3230,floors:3,along:12,deep:9,color:dark},
  {u:3246,floors:1,along:10,deep:8,color:dark,tiles:true},{u:3262,floors:2,along:10,deep:8,color:brick},
  {u:3278,floors:3,along:11,deep:9,color:grey},{u:3294,floors:1,along:10,deep:8,color:brick,tiles:true},
  {u:3310,floors:3,along:11,deep:9,color:grey},{u:3326,floors:1,along:10,deep:8,color:dark,tiles:true},
  {u:3342,floors:2,along:10,deep:8,color:brick},{u:3358,floors:1,along:11,deep:8,color:dark,tiles:true},
  {u:3374,floors:3,along:10,deep:9,color:grey},{u:3390,floors:2,along:10,deep:8,color:brick},
  {u:3406,floors:4,along:11,deep:9,color:pale},{u:3422,floors:1,along:10,deep:8,color:dark,tiles:true},
  {u:3438,floors:3,along:11,deep:9,color:grey},{u:3454,floors:2,along:10,deep:8,color:brick},
  {u:3470,floors:4,along:11,deep:9,color:grey},{u:3486,floors:1,along:10,deep:8,color:brick,tiles:true},
  {u:3502,floors:4,along:11,deep:9,color:pale},{u:3518,floors:2,along:10,deep:8,color:dark},
  {u:3534,floors:4,along:11,deep:9,color:grey},{u:3560,floors:1,along:10,deep:8,color:brick,tiles:true},
  {u:3576,floors:3,along:11,deep:9,color:pale},{u:3592,floors:2,along:10,deep:8,color:brick},
  {u:3609,floors:5,along:12,deep:9,color:grey},{u:3625,floors:1,along:10,deep:8,color:dark,tiles:true},
  {u:3641,floors:5,along:11,deep:9,color:grey},{u:3658,floors:2,along:10,deep:8,color:brick},
  {u:3675,floors:5,along:12,deep:9,color:pale},{u:3692,floors:4,along:11,deep:9,color:grey},
  {u:3709,floors:2,along:10,deep:8,color:brick},{u:3726,floors:5,along:12,deep:9,color:grey},
  {u:3743,floors:3,along:11,deep:9,color:brick},
  // The long brick block fills the window at 390 s.
  {u:3768,floors:5,along:24,deep:10,color:0xa26a54,stairs:true},
  {u:3793,floors:4,along:11,deep:9,color:grey},{u:3810,floors:2,along:10,deep:8,color:brick},
  {u:3827,floors:5,along:12,deep:9,color:pale},{u:3844,floors:3,along:11,deep:9,color:grey}
]
const storey=2.8

/** The nearest depth behind the screen that is clear of streets, water and
 * mapped roofs. Undefined where the land leaves no room. */
export function villaDepth(b:Batch,place:Place,h:House){
  const land=vergeLand.get(b.course)
  if(!land?.ground)return
  for(let front=6.5;front<=13;front+=1.3){
    let clear=true
    for(const u of [-.5,0,.5])for(const v of [0,.5,1]){
      const {d,x}=place(h.u+u*h.along,front+v*h.deep),p=b.coord(d,x,0)
      if(onStreet(b.kit,p.x,p.z,.6)||!land.plantingClear(p.x,p.z,1)||(land.roofAt?.(p.x,p.z)??-Infinity)>-Infinity){clear=false;break}
    }
    if(clear)return front
  }
}

export function sangbongVillas(b:Batch,near:number,far:number,place:Place,dir:number){
  const land=vergeLand.get(b.course)
  for(const h of houses){
    if(h.u<near||h.u>=far)continue
    const front=villaDepth(b,place,h)
    if(front===undefined)continue
    const {d,x}=place(h.u,front+h.deep/2),face=place(h.u,front),s=Math.sign(x-face.x)
    const p=b.coord(d,x,0),base=land!.ground!(p.x,p.z)-p.y,rng=random(h.u*7919)
    // The line runs on a viaduct here, so the listed storeys are the ones seen
    // above the parapet: low roofs end at the window and flats rise past it.
    const crown=[2.6,3.4,4.8,6.6,8][h.floors-1]+rng()*.7
    const floors=Math.max(1,Math.round((crown-base-.4)/storey)),top=base+floors*storey+.4
    const box=(key:string,u:number,v:number,y:number,along:number,deep:number,high:number,color:number)=>
      b.box(key,d+dir*u,face.x+s*v,y,deep,high,along,color)
    box('base',0,h.deep/2,(base-1+top)/2,h.along,h.deep,top-base+1,h.color)
    if(h.tiles){
      box('base',0,h.deep/2,top+.12,h.along+1,h.deep+1,.24,0x8b4a40)
      box('base',0,h.deep/2,top+.5,h.along*.72,h.deep*.66,.55,0x93503f)
      box('base',0,h.deep/2,top+.95,h.along*.5,h.deep*.24,.4,0x7f4338)
    }else{
      // Parapet, green roof coat, stair head and water tank.
      box('base',0,h.deep/2,top+.03,h.along-.4,h.deep-.4,.06,0x5d7f6c)
      for(const v of [.1,h.deep-.1])box('base',0,v,top+.4,h.along+.16,.2,.8,0xb9b9b1)
      for(const u of [-1,1])box('base',u*(h.along/2-.02),h.deep/2,top+.4,.2,h.deep,.8,0xb9b9b1)
      if(h.floors>2){
        box('base',h.along*.22,h.deep*.62,top+1.2,3,3,2.4,h.color)
        box('base',-h.along*.25,h.deep*.6,top+.95,1.6,1.6,1.5,rng()<.5?0x9fb0b8:0xcfc9a6)
      }
    }
    const bays=h.stairs?6:h.along>10.5?3:2
    for(let f=0;f<floors;f++){
      const y=base+.4+f*storey+1.55
      box('base',0,-.04,base+.4+f*storey,h.along,.1,.16,f?0xa9a69c:0x77736c)
      for(let k=0;k<bays;k++){
        const u=((k+.5)/bays-.5)*h.along*.94+(h.stairs?Math.sign(k-2.5)*.7:0)
        const small=(k+f*(h.stairs?0:1))%3===1
        const [w,t]=small?[1.1,.5]:[1.9,1.25]
        box('paint',u,-.05,y+(small?.3:0),w+.16,.1,t+.16,0xdadbd6)
        box('base',u,-.09,y+(small?.3:0),w,.06,t,0x3e4a4e)
        if(!small)box('paint',u,-.13,y,.07,.04,t,0xdadbd6)
      }
      // Side windows, seen before and after passing the house.
      for(const e of [-1,1])box('base',e*(h.along/2+.02),h.deep*.45,y,.08,1.5,1.1,0x46535a)
      if(rng()<.4){
        const u=(rng()-.5)*h.along*.6
        box('base',u,-.22,y-1.05,.85,.34,.6,0xd2d3cc)
      }
    }
    if(h.stairs)box('base',0,-.06,(base+1+top)/2,2.2,.12,top-base-1.2,0x9fb4b8)
  }
}
