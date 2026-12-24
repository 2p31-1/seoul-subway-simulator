import {Vector3} from 'three'
import {canvasMap} from './materials.ts'
import type {Batch} from './geometry.ts'
import type {SeoulLand} from './seoul-land.ts'
import {shellHeight,shellRoof,underShell} from './stations/shell-roof.ts'
import {capRoof,escalatorHeads,exitForm,exitPole,flareRoof,frontSteps,frontVisor,ironRail,lanes,pierRoof,pierSigns,riser,roofHead,roundWalls,slopedRoof,stonePosts,tinted,trussRoof,barrelRoof} from './stations/exit-form.ts'
import {board,curved,exitShape,frameRoof,gate,hood,portal,ramp,wedge} from './exit-shape.ts'
import {stairwell,stairwellMaterials,wellTint} from './stairwell.ts'
import {streetLiftRows} from './stations/street-lifts.ts'
import entries from '../../native/metal/src/port/data/subway-entrances.json' with {type:'json'}

// The map contains one public entrance regardless of the number of
// services using the platforms below it. See docs/seoul-subway-entrances.md.
export type Entry=typeof entries[number]
const tiles=new Map<string,Entry[]>()
for(const item of entries){
  const key=Math.floor(item.x/176)+','+Math.floor(item.z/176)
  if(!tiles.has(key))tiles.set(key,[])
  tiles.get(key)!.push(item)
}

export const entrances:readonly Entry[]=entries
/** The entrances of the tiles around a point. */
export function *entrancesNear(x:number,z:number){
  const u=Math.floor(x/176),v=Math.floor(z/176)
  for(let i=u-1;i<=u+1;i++)for(let j=v-1;j<=v+1;j++)yield* tiles.get(i+','+j)??[]
}

/** Whether a post of this radius stands in an entrance or on the paving
 * people cross to reach its first step. */
export function atEntrance(x:number,z:number,radius:number){
  for(const e of entrancesNear(x,z)){
    const dx=x-e.x,dz=z-e.z,s=Math.sin(e.yaw),c=Math.cos(e.yaw)
    const u=dx*c-dz*s,v=dx*s+dz*c,ahead=Math.min(3,Math.max(1.6,e.apron[2]))
    if(Math.abs(u)<e.width/2+radius&&v<e.length/2+radius&&v>-e.length/2-ahead-radius)return true
    if(e.station==='진접'&&exitForm(e).shell&&underShell(u,v,radius))return true
  }
  return streetLiftRows.some(e=>Math.hypot(x-e.x,z-e.z)<2.4+radius)
}

type Land=Pick<SeoulLand,'ground'|'onTrack'>
/** The lowest and the highest ground under an entrance. Nothing where none
 * can be built: on a track, a cliff or beyond the map. */
export function entranceLevels(land:Land,{x,z,width:w,length:l,yaw}:Entry):[number,number]|undefined{
  if(land.onTrack(x,z,w,l,-yaw))return
  const s=Math.sin(yaw),c=Math.cos(yaw),edge=w/2-.13,grades=[land.ground(x,z)]
  for(const u of [-edge,edge])for(const v of [-l/2,l/2])grades.push(land.ground(x+c*u+s*v,z-s*u+c*v))
  const low=Math.min(...grades),high=Math.max(...grades)
  if(Number.isFinite(low+high)&&high-low<=2.5)return [low,high]
}

export function subwayEntrances(b:Batch,land:Land,tile:string){
  for(const e of tiles.get(tile)??[]){
    const {x,z,width:w,length:l,yaw,roof,wall,tint}=e
    const levels=entranceLevels(land,e)
    if(!levels)continue
    const [low,high]=levels
    const s=Math.sin(yaw),c=Math.cos(yaw),front=-l/2,back=l/2,edge=w/2-.13
    const ground=(u:number,v:number)=>land.ground(x+c*u+s*v,z-s*u+c*v)
    const form=exitForm(e),y=high+(form.steps?form.steps*riser+.02:e.curb?.52:.12)
    const point=(u:number,h:number,v:number)=>new Vector3(x+c*u+s*v,y+h,z-s*u+c*v)
    const box=(mat:string,u:number,h:number,v:number,a:number,bh:number,d:number,color:number)=>
      b.block(mat,x+c*u+s*v,y+h,z-s*u+c*v,a,bh,d,color,yaw)
    const frame=0x959fa0,dark=0x303b40
    const canopy=roof!=='open',attached=roof==='wall',arch=roof==='arch'
    const kind=exitShape(e),{shape}=kind,own=shape!=='plain'||form.slope||form.cap||form.truss||form.barrel||form.shell||form.flare
    const site={point,box,ground:(u:number,v:number)=>ground(u,v)-y,frame,tint,glaze:form.glaze}
    const [over,pane]=form.glaze??[]
    /** These roofs bring their own posts and panes. */
    const skirt=y-low+.25
    // Exits stand on pale granite. The scanned granite map is dark brown.
    box('base',0,-skirt/2,0,w,skirt,l,0x999991)
    // Local pavement extends to the free space between neighbouring map footprints.
    const [left,right,ahead,rear]=e.apron
    const pavement=(u:number,v:number)=>point(u,ground(u,v)-y+.05,v)
    // Without steps the paving slopes up to the threshold.
    const foot=(u:number,v:number)=>form.steps?pavement(u,v):point(u,0,v)
    const inside=[foot(-w/2,front),foot(w/2,front),foot(w/2,back),foot(-w/2,back)]
    const outside=[pavement(-w/2-left,front-ahead),pavement(w/2+right,front-ahead),
      pavement(w/2+right,back+rear),pavement(-w/2-left,back+rear)]
    for(const [i,distance] of [ahead,right,rear,left].entries()){
      if(distance<=0)continue
      const j=(i+1)%4
      b.quad('tile',inside[i],inside[j],outside[j],outside[i],0xbfbcb6,1.2)
    }
    if(form.steps)frontSteps(e,site,form.steps,skirt)
    else if(ahead>0){
      const end=(u:number)=>point(u,ground(u,front-ahead)-y+.08,front-ahead)
      b.quad('paint',point(-.15,.026,front),point(.15,.026,front),end(.15),end(-.15),0xf1c046)
    }
    if(!form.steps)box('paint',0,.014,front+.34,w-.43,.028,.29,0xf1c046)
    if(attached||e.above){
      box('glass',0,1.32,back-.12,w-.32,2.64,.12,0x738e94)
      for(const side of [-1,1])box('steel',side*.05,1.33,back-.22,.055,2.66,.085,frame)
    }else{
      // Only the mouth is above the terrain. The opaque pavement stays
      // intact and the panel shows the stairs that go down below it.
      stairwellMaterials(b.kit)
      const lining=wellTint(e.station,wall)
      box(stairwell,0,.015,.28,w-.31,.03,l-.96,lining)
      // The same tiles go on above the ground, up to the coping or the glass.
      box('base',0,.49,back-.214,w-.5,.92,.014,lining)
      if(!form.round)for(const side of [-1,1]){
        const h=wall==='glass'?.27:.95
        box('base',side*(edge-.114),.03+h/2,.28,.012,h,l-.96,lining)
      }
      const flights=lanes(w,form.mouth)
      if(form.mouth)escalatorHeads(b,e,site,flights)
      box('base',0,.485,back-.108,w-.25,.97,.2,0xbdbbb3)
    }
    if(form.round)roundWalls(b,e,site)
    else for(const sign of [-1,1]){
      const u=sign*edge
      box('base',u,.155,0,.22,.31,l,0x938f8b)
      const glass=wall==='glass'
      box(glass?'glass':wall==='granite'?'base':wall,u,.657,0,glass?.048:.181,.71,l-.13,glass?0xc5dcdf:0xbebdb6)
      box('steel',u,1.034,0,.195,.076,l,frame)
      b.rod('steel',point(u-sign*.14,.86,front),point(u-sign*.14,.86,back),.037,frame)
      const n=Math.ceil(l/1.97)
      for(let i=0;i<=n;i++){
        const v=front+.11+i*(l-.22)/n
        box('steel',u,.679,v,.096,.78,.083,frame)
        box('steel',u-sign*.07,.86,v,.17,.04,.04,frame)
        if(canopy&&!own)box('steel',u,1.87,v,.112,1.89,.112,tint)
      }
      if(!canopy||own)continue
      box('steel',u,2.79,0,.176,.167,l,tint)
      box('lamp',u-sign*.098,2.697,0,.083,.056,l*.61,0xf3f4e6)
      if(!form.pier&&(roof==='glass'||arch))box(pane===undefined?'glass':tinted,u,1.91,0,.029,1.69,l-.22,pane??0x87bfc7)
    }
    if(kind.stone)stonePosts(b,e,site)
    if(kind.iron)ironRail(b,e,site)
    const fascia=form.cap?capRoof(b,e,site):undefined
    if(form.shell)shellRoof(b,site)
    else if(form.slope||shape==='slope')slopedRoof(b,e,site,form)
    else if(shape==='curve')frameRoof(b,e,site,curved(e))
    else if(shape==='portal')portal(b,e,site)
    else if(shape==='wedge')wedge(b,e,site)
    else if(shape==='ramp')ramp(b,e,site)
    else if(shape==='gate')gate(b,e,site)
    else if(shape==='hood')hood(b,e,site)
    else if(form.truss)trussRoof(b,e,site,form.gable)
    else if(form.barrel)barrelRoof(b,e,site,lanes(w,form.mouth))
    else if(form.flare)flareRoof(b,e,site)
    else if(form.pier)pierRoof(b,e,site)
    else if(arch){
      const hp=(i:number,v:number)=>point(w*i/10,3.38-.022*i*i,v)
      for(let i=-5;i<5;i++){
        b.quad(over===undefined?'glass':tinted,hp(i,front),hp(i,back),hp(i+1,back),hp(i+1,front),over??tint)
        for(const v of [front+.06,0,back-.06])b.rod('steel',hp(i,v),hp(i+1,v),.047,frame)
      }
    }else if(canopy&&!fascia){
      const glass=roof==='glass'
      box(glass?over===undefined?'glass':tinted:'base',0,2.885,0,w,glass?.065:.235,l,glass?over??tint:tint)
      for(const v of [front+.06,0,back-.06])box('steel',0,2.83,v,w,.117,.119,frame)
    }
    if(form.visor)frontVisor(e,site)
    if(form.head)roofHead(b,e,site,form.head)
    // The compact number panel sits on the canopy fascia, or on the
    // free-standing post at an uncovered stair. Local +Z points inside.
    const pole='Seoul exit '+(canopy&&!form.flare?'pole ':'')+e.node
    if(kind.pole&&exitPole(b,e,site,kind.pole,pole)&&(!canopy||kind.bare||form.flare))continue
    if(form.pier){pierSigns(b,e,site);continue}
    const key='Seoul exit '+e.node,plate=board(e,shape)
    if(plate){
      const {h,v,width,height,size:[pw,ph],back:cased}=plate
      if(cased)box('rubber',0,h,v,width+.05,height+.05,.12,dark)
      if(!b.kit.has(key))b.kit.sign(key,canvasMap(pw,ph,(p,w,h)=>{
        const title=(text:string,x:number,y:number,size:number,width:number,color='#f8f7ee')=>{
          p.fillStyle=color;p.font='700 '+size+'px Seoul,"Malgun Gothic",sans-serif';p.fillText(text,x,y,width)
        }
        p.fillStyle=plate.blue?'#2456a8':shape==='wedge'?'#8d8a84':shape==='hood'?'#5b5e62':'#26282b';p.fillRect(0,0,w,h)
        p.textAlign='center';p.textBaseline='middle'
        if(shape==='portal'){title(e.exit,w/2,h*.46,74,w-14,'#f2b92c');title(e.station,w/2,h*.88,17,w-8)}
        else if(plate.blue){
          p.fillStyle='#8fc31f';p.beginPath();p.arc(40,32,20,0,Math.PI*2);p.fill()
          title(e.station,170,33,38,200);title(e.en,350,34,18,130);title(e.exit,478,33,42,50)
        }else{title(e.station,170,33,40,250);title(e.en,375,35,20,140);title(e.exit,476,33,42,58,'#ffca34')}
      }))
      b.ownSign(key)
      box(key,0,h,v-.066,width,height,.008,0xffffff)
      continue
    }
    // The narrow brown board of the city's operator, on the lintel of a barrel.
    const narrow=form.city||form.barrel
    const u=fascia?fascia.u:canopy?0:edge-.1,h=fascia?fascia.h:form.barrel?2.74:narrow?2.44:canopy?2.526:2.05,v=fascia?fascia.v+.045:front+(form.barrel?-.4:narrow?.5:.097)
    if(!canopy)box('steel',u,1.1,v,.116,2.2,.125,dark)
    const height=fascia?.34:narrow?.27:canopy?.463:1.68,width=fascia?height*6:narrow?Math.min(w-.6,2.7):canopy?Math.min(w-.4,3.3):.465
    box('rubber',u,h,v,fascia?.width??width,height,narrow?.09:.14,narrow?0x352c30:dark)
    if(form.shell)for(const o of [-1.1,1.1])b.rod('steel',point(u+o,h+height/2,v),point(u+o,shellHeight(u+o,v),v),.02,frame)
    if(!b.kit.has(key)){
      const map=canvasMap(narrow?512:canopy?384:96,narrow?52:canopy?64:320,(p,w,h)=>{
        p.fillStyle=narrow?'#3a3034':'#24353e';p.fillRect(0,0,w,h)
        p.textAlign='center';p.textBaseline='middle'
        const title=(text:string,x:number,y:number,size:number,width:number,color='#f8f7ee')=>{
          p.fillStyle=color
          p.font='700 '+size+'px Seoul,"Malgun Gothic",sans-serif'
          p.fillText(text,x,y,width)
        }
        if(narrow){
          title(e.station,w/2-24,27,31,190);title(e.en,w/2+Math.min(95,e.station.length*15.5)+22,28,11,90);title(e.exit,470,27,33,56,'#e3a53a')
        }else if(canopy){
          title(e.station,150,22,34,270)
          title(e.en,150,51,18,270)
          title(e.exit,340,33,46,76,'#ffca34')
        }else{
          title(e.exit,48,36,54,84,'#ffca34')
          title('출입구',48,78,20,88)
          const chars=Array.from(e.station),pitch=Math.min(42,205/chars.length)
          chars.forEach((ch,i)=>title(ch,48,201+pitch*(i-(chars.length-1)/2),pitch*.88,80))
        }
      })
      b.kit.sign(key,map)
    }
    b.ownSign(key)
    box(key,u,h,v-(narrow?.049:.074),width-.025,height-.024,.006,0xffffff)
  }
}
