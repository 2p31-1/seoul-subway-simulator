import type {Batch} from '../geometry.ts'
import {barrelStair,liftTower} from './hall-front.ts'
import type {Hall} from './gyeongin-halls.ts'

// Gasan Digital Complex: the east front along the road (#19867, #26987,
// #19262, #19868) and the west side on posts (#19263, #27808). u runs from the
// stopping centre towards Sinchang. Both lie within the OSM footprint; heights
// are estimates from the doors and people in the photographs.
const cream=0xd6cdb6,panel=0xcdbfae,sash=0xc6c791,ground=-1.7,glass=0x4f9184
// Cover over the stairs: low towards Sinchang, up to the lift, down again.
const cover:readonly (readonly [number,number])[]=[[38.4,4.9],[33.5,4.9],[24.5,7.7],[21.5,7.7],[13.2,10.7],[11,10.7],[3.2,8.2]]
/** Street line, and the wall behind the round cover of exit 1. */
const street=21.2,back=17.2,mouth=3.2,north=-17.4

export function gasanStreet(b:Batch,centre:number,way:number,s:number,hall:Hall,axis:(d:number)=>number,band?:string){
  const inner=Math.abs(s<0===way>0?hall.left:hall.right)+.15
  const at=(u:number,x:number,y:number)=>b.coord(centre+way*u,axis(centre+way*u)+s*x,y)
  type P=ReturnType<typeof at>
  const both=(key:string,p:[P,P,P,P],color:number,tile?:number)=>{
    b.quad(key,...p,color,tile);b.quad(key,p[3],p[2],p[1],p[0],color,tile)
  }
  const post=(u:number,x:number,low:number,high:number,w=.55)=>b.box('front-panel',centre+way*u,axis(centre+way*u)+s*x,(low+high)/2,w,high-low,w,cream)
  for(let i=1;i<cover.length;i++){
    const [u,y]=cover[i-1],[v,h]=cover[i]
    for(const [x,o] of [[street,1],[inner,-1]]){
      const strip=(low:number,high:number,out:number,key:string,color:number,foot=false)=>
        both(key,[at(u,x+o*out,foot?low:y+low),at(v,x+o*out,foot?low:h+low),at(v,x+o*out,h+high),at(u,x+o*out,y+high)],color,2.4)
      strip(ground-.6,-2.95,0,'front-panel',panel,true)
      strip(-3.05,-1.75,.1,'base',sash)
      strip(-1.75,-.3,-.25,'base',0x2c3131)
      strip(-.42,.06,.5,'base',cream)
    }
    both('base',[at(u,street+.5,y+.06),at(v,street+.5,h+.06),at(v,inner-.5,h+.06),at(u,inner-.5,y+.06)],cream)
    both('base',[at(u,street+.5,y-.42),at(v,street+.5,h-.42),at(v,inner-.5,h-.42),at(u,inner-.5,y-.42)],0xa9a492)
  }
  for(const [u,y] of cover)for(const x of [street+.06,inner-.06])post(u,x,ground-.6,y-.4)
  for(const [u,y] of [cover[0],cover[cover.length-1]])
    both('front-panel',[at(u,inner,ground-.6),at(u,street,ground-.6),at(u,street,y-.4),at(u,inner,y-.4)],panel,2.4)
  // Small windows, and the shuttered rooms between the two lifts.
  for(const u of [30.5,27,18.5])b.box('steel',centre+way*u,axis(centre+way*u)+s*(street+.02),.9,.08,1.1,1.3,0x4a565c)
  b.box('steel',centre+way*10.2,axis(centre+way*10.2)+s*(street+.03),-.35,.1,2.5,4.4,0x8d9793)
  // Exit 1: a tall plain wall, the glazed passage on it and the round cover.
  both('front-panel',[at(mouth,back,ground-.6),at(north,back,ground-.6),at(north,back,6.7),at(mouth,back,6.7)],panel,2.4)
  both('steel',[at(mouth,back,6.7),at(north,back,6.7),at(north,back,10),at(mouth,back,10)],glass)
  for(const u of [north,mouth]){
    both('front-panel',[at(u,inner,ground-.6),at(u,back,ground-.6),at(u,back,6.7),at(u,inner,6.7)],panel,2.4)
    both('steel',[at(u,inner,6.7),at(u,back,6.7),at(u,back,10),at(u,inner,10)],glass)
  }
  // The passage beyond the end wall of the hall is closed towards the tracks.
  both('front-panel',[at(-12,inner,ground-.6),at(north,inner,ground-.6),at(north,inner,10),at(-12,inner,10)],panel,2.4)
  for(let i=0;i<=11;i++)post(mouth+(north-mouth)*i/11,back+.04,6.7,10,.1)
  for(const y of [6.75,8.4,9.95])both('base',[at(mouth,back+.06,y-.06),at(north,back+.06,y-.06),at(north,back+.06,y+.06),at(mouth,back+.06,y+.06)],0xe0e3de)
  for(const y of [10.02,10.3])both('base',[at(mouth+.3,inner-.2,y),at(north-.3,inner-.2,y),at(north-.3,back+.4,y),at(mouth+.3,back+.4,y)],cream)
  both('base',[at(mouth+.3,back+.4,10.02),at(north-.3,back+.4,10.02),at(north-.3,back+.4,10.3),at(mouth+.3,back+.4,10.3)],cream)
  // Plain wall below the round cover, towards the road.
  both('front-panel',[at(mouth-1.2,street-.05,ground-.6),at(north,street-.05,ground-.6),at(north,street-.05,6.6),at(north+2,street-.05,6.6)],panel,2.4)
  both('front-panel',[at(north,back,ground-.6),at(north,street-.05,ground-.6),at(north,street-.05,6.6),at(north,back,6.6)],panel,2.4)
  const x=s*back
  barrelStair(b,centre+way*(north+.9),way,x,s,7.62,{...hall,wall:panel,porch:0x4fa48c},axis,band)
  for(const [u,rise] of [[14.8,-.3],[6.6,1.2]])
    liftTower(b,centre+way*u,s*(street-1.5),s,{...hall,lift:{glass,crown:0x6d9d92,rise}},axis)
}

/** Round posts under the glazed hall over the square in the west. */
export function gasanPosts(b:Batch,a:number,z:number,from:number,to:number,s:number,top:number,axis:(d:number)=>number){
  const n=Math.max(1,Math.round((z-a-2)/6.5)),m=Math.max(1,Math.round((to-from-1.6)/6))
  for(let i=0;i<=n;i++)for(let j=0;j<=m;j++){
    const d=a+1+(z-a-2)*i/n
    b.pole('cement',d,axis(d)+s*(from+.8+(to-from-1.6)*j/m),(top-2.3)/2,.36,top+2.3,0xbdb8ab)
  }
}
