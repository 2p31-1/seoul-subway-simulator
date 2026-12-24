import * as T from 'three'
import type {Batch,ProfilePoint} from '../geometry.ts'
import {finishPitch,type Wall} from '../platform-finish.ts'
import {wallLetters} from './wall-letters.ts'
import data from '../../../native/metal/src/port/data/wall-patterns.json' with {type:'json'}

// Tile patterns of the individual platform walls on lines 2 to 6. Every
// layer lies on the wall itself and repeats its joints, so the photographs
// only have to supply heights, widths and colours. Heights are in metres
// above the platform. A negative height counts down from the ceiling.
type Span={from?:number,to?:number}
type Layer=Span&{plain?:boolean,/** Another tile than the wall behind. */wall?:Wall}&(
  /** Courses along the whole wall. */
  {kind:'band',from:number,to:number,color:string}|
  /** Upright strips. `names` centres them on the station name boards. */
  {kind:'pier',width:number,every:number,at?:number[],names?:boolean,color:string}|
  /** Panels of a fixed width in a repeating order of colours. With `cove`
   * they bend over to the ceiling in a quarter circle of that radius. */
  {kind:'run',width:number,colors:string[],cove?:number}|
  /** Tile pictures, top course first. A dot leaves the wall as it is. */
  {kind:'tiles',from:number,rows:string[],colors:Record<string,string>,every?:number}|
  /** Diagonal stripes, at 45 degrees unless `lean` gives another run per rise. `at` repeats them within each period. */
  {kind:'slant',width:number,every:number,at?:number[],lean?:number,color:string}|
  /** Upright stripes that bend once at height `turn`. One stands behind every
   * name board. Towards both ends of the platform they close up, `step` apart,
   * until the wall between them has shrunk to nothing. */
  {kind:'chevron',width:number,step:number,shrink:number,turn:number,lean:number,color:string}|
  /** The station name on the joint `base` between a pale and a brown stripe of the
   * width `stripe`. With `lean` they are the stripes of a `slant` layer, `width` along the wall. */
  {kind:'letters',base:number,stripe:number,every:number,first?:number,width?:number,lean?:number}|
  /** Glazed panels of long tiles. Every column repeats its own colours upwards. */
  {kind:'glazed',from:number,to:number,every:number,at:number,cell:[width:number,height:number],columns:string[][]}|
  /** Half discs standing on the skirting inside a stone rim. */
  {kind:'arch',radius:number,rim:number,every:number,rimColor:string,colors:string[]}
)
type Row={route:string,id:string,dir:number,wall?:Wall,tile?:string,layers?:Layer[]}
export type WallPattern=Readonly<{wall?:Wall,tile?:number,layers:readonly Layer[]}>

const rows=new Map<string,WallPattern>()
for(const {route,id,dir,wall,tile,layers=[]} of data as Row[])
  rows.set(route+'/'+id+'/'+dir,{wall,tile:tile===undefined?undefined:parseInt(tile.slice(1),16),layers})
/** Direction zero is the finish common to both walls. A row for one
 * direction replaces it, because the two sides are often different. */
export function wallPattern(route:string,id:string,dir:number):WallPattern|undefined{
  return rows.get(route+'/'+id+'/'+dir)??rows.get(route+'/'+id+'/0')
}

/** Height and length of one tile on each kind of wall. */
const unit:Record<Wall,[number,number]>={square:[.2,.2],mosaic:[.1,.1],hex:[.0525,.06],brick:[.1,.2],course:[.1,.2],upright:[.2,.1],wide:[.2,.3],panel:[.6,1.2],sheet:[.72,1.6],ribbed:[.48,.48],marble:[.6,.6],granite:[.4,.8],speckle:[.6,1.2],board:[2.7,.45]}
export type WallFace={
  a:number,z:number,x:number,sign:number,floor:number,top:number
  centre:number,half:number,dir:number,wall:Wall,light:(d:number)=>number
  /** Falloff of the wall behind, see wallLight. */
  shade:readonly [number,number][]
}
const foot=-.36
function falloff(at:readonly [number,number][],h:number){
  const i=Math.max(1,at.findIndex(([y],i)=>i&&h<=y)),[p,k]=at[i-1],[q,l]=at[i]??at[at.length-1]
  return k+(l-k)*Math.min(1,Math.max(0,(h-p)/(q-p||1)))
}
export function paintWall(b:Batch,pattern:WallPattern,w:WallFace){
  const {a,z,x,sign,floor,top,centre,half,dir,wall,light}=w,shade=(h:number)=>falloff(w.shade,h)
  // Name boards repeat at every third bay counted from the first one.
  const boards=[centre]
  for(let d=centre-Math.floor((half-3)/4.7)*4.7+4.7;d<z-2.06;d+=14.1)if(Math.abs(d-centre)>=1)boards.push(d)
  pattern.layers.forEach((layer,order)=>{
    const kind=layer.wall??wall,[rise,run]=unit[kind],key='wall-'+kind,pitch=finishPitch[`wall-${kind}`]
    const origin=Math.round(centre/pitch)*pitch
    const course=(h:number)=>foot+Math.round(((h<0?top+h:floor+h)-foot)/rise)*rise
    const level=(h:number|undefined,rest:number,plain?:boolean)=>
      h===undefined?rest:Math.min(top,plain?h<0?top+h:floor+h:course(h))
    const joint=(d:number)=>Math.round(d/run)*run
    const face=x+sign*(.007+.003*order),mat=layer.plain?'paint':key,tile=layer.plain?1:pitch
    const strip=(d:number,e:number,low:number,high:number,color:string)=>{
      d=Math.max(a,d);e=Math.min(z,e)
      if(e-d<.02||high-low<.01)return
      const points:ProfilePoint[]=[low,...[.86,1.36,2.7].filter(h=>h>low+.02&&h<high-.02),high].map(h=>[face,h,shade(h)])
      b.sweep(mat,d,e,points,color,tile,3.2,undefined,light,false,undefined,layer.plain?0:origin)
    }
    const low=level(layer.from,foot,layer.plain),high=level(layer.to,top,layer.plain)
    if(layer.kind==='band')strip(a,z,low,high,layer.color)
    else if(layer.kind==='pier'){
      const {at=[0],width,every,color}=layer,put=(d:number)=>{
        const from=layer.plain?d-width/2:joint(d-width/2)
        strip(from,from+(layer.plain?width:Math.max(run,joint(width))),low,high,color)
      }
      if(layer.names)for(const d of boards)for(const o of at)put(d+o*dir)
      else for(let i=-Math.ceil(half/every);i<=half/every;i++)for(const o of at)put(centre+(i*every+o)*dir)
    }else if(layer.kind==='run'){
      const n=layer.colors.length,start=joint(a),count=Math.ceil((z-start)/layer.width)
      const middle=Math.round((centre-start)/layer.width)
      for(let i=0;i<=count;i++){
        const color=layer.colors[((i-middle)*dir%n+n)%n],from=start+i*layer.width,r=layer.cove??0
        strip(from,from+layer.width,low,Math.min(high,top-r),color)
        const d=Math.max(a,from),e=Math.min(z,from+layer.width)
        if(!r||e-d<.02)continue
        const bend:ProfilePoint[]=[]
        for(let k=0;k<=6;k++){
          const u=k*Math.PI/12,h=top-r+r*Math.sin(u)
          bend.push([face+sign*r*(1-Math.cos(u)),h,shade(h)])
        }
        b.sweep(key,d,e,bend,color,pitch,3.2,undefined,light,false,undefined,origin)
      }
    }else if(layer.kind==='tiles'){
      const length=layer.rows[0].length,every=layer.every??length*run,base=course(layer.from)
      for(let i=-Math.ceil(half/every);i<=half/every;i++)layer.rows.forEach((row,k)=>{
        const y=base+(layer.rows.length-1-k)*rise
        for(let j=0;j<length;){
          let n=1
          while(j+n<length&&row[j+n]===row[j])n++
          const color=layer.colors[row[j]],u=i*every+(j-length/2)*run
          if(color){
            const d=joint(centre+(dir>0?u:-u-n*run))
            strip(d,d+n*run,y,Math.min(top,y+rise),color)
          }
          j+=n
        }
      })
    }else if(layer.kind==='glazed'){
      const [width,height]=layer.cell,n=layer.columns.length,rows=Math.round((high-low)/height)
      for(let i=-Math.ceil(half/layer.every);i<=half/layer.every;i++)layer.columns.forEach((colors,j)=>{
        const d=centre+(i*layer.every+layer.at)*dir+(j-n/2)*width
        // The second colour fills the column, the first lies over every other tile.
        strip(d,d+width,low,high,colors[1])
        for(let k=0;k<rows;k+=2)if(d>a&&d+width<z)b.sweep('paint',d,d+width,
          [[face+sign*.002,low+k*height,shade(low+k*height)],[face+sign*.002,Math.min(high,low+(k+1)*height),shade(low+(k+1)*height)]],colors[0],1,3.2,undefined,light)
      })
    }else if(layer.kind==='slant'){
      const color=new T.Color(layer.color),h=high-low,rise=dir*(layer.lean??1)
      for(let i=-Math.ceil(half/layer.every);i<=half/layer.every;i++)for(const o of layer.at??[0]){
        const d=centre+(i*layer.every+o)*dir
        if(Math.min(d,d+h*rise)<a||Math.max(d,d+h*rise)+layer.width>z)continue
        // Three lifts follow the vertical falloff of the lamps.
        for(let j=0;j<3;j++){
          const u=h*j/3,v=h*(j+1)/3
          b.quad(mat,b.coord(d+u*rise,face,low+u),b.coord(d+u*rise+layer.width,face,low+u),b.coord(d+v*rise+layer.width,face,low+v),b.coord(d+v*rise,face,low+v),
            color.clone().multiplyScalar(shade(low+(u+v)/2)*light(d+(u+v)/2*rise)),tile)
        }
      }
    }else if(layer.kind==='chevron'){
      const {width,step,shrink,lean}=layer,bend=course(layer.turn),color=new T.Color(layer.color)
      const levels=[low,(low+bend)/2,bend,(bend+high)/2,high]
      // Both edges are given at the skirting.
      const stripe=(from:number,to:number)=>{
        const edge=(d:number,h:number)=>Math.max(a,Math.min(z,d+(bend-Math.abs(h-bend)-low)*lean*dir))
        for(let k=0;k<4;k++){
          const u=levels[k],v=levels[k+1],p=edge(from,u),q=edge(to,u),r=edge(to,v),s=edge(from,v)
          if(q-p+r-s<.02)continue
          b.quad(mat,b.coord(p,face,u),b.coord(q,face,u),b.coord(r,face,v),b.coord(s,face,v),
            color.clone().multiplyScalar(shade((u+v)/2)*light((p+q)/2)),tile)
        }
      }
      let reach=0
      for(const inward of [1,-1]){
        const end=centre-inward*half
        // Start beyond the end, so the lean leaves no wedge of bare wall.
        let last=-2*step
        for(let i=1;i*shrink<step;i++){
          const next=i*step-i*shrink/2,p=end+inward*last,q=end+inward*next
          stripe(Math.min(p,q),Math.max(p,q))
          last=i*step+i*shrink/2;reach=next
        }
      }
      for(const d of boards)if(Math.abs(d-centre)<half-reach-step)stripe(d+.5*dir-width/2,d+.5*dir+width/2)
    }else if(layer.kind==='letters'){
      const {base,stripe,every,first=0,width=0,lean=0}=layer,rise=dir*lean,l=stripe*4.2
      for(let i=-Math.ceil(half/every);i<=half/every;i++){
        // The pale stripe is above the brown one, before it on a rising joint.
        const d=centre+(i*every+first)*dir+(floor+base-foot)*rise+(rise<0?width:0)
        if(d-l>a&&d+l<z)wallLetters(b,d,face,floor+base,rise,stripe,sign,new T.Color().setScalar(shade(floor+base)*light(d)))
      }
    }else{
      const {radius,rim,every,rimColor,colors}=layer,parts=9
      for(let i=-Math.ceil(half/every);i<=half/every;i++){
        const d=centre+(i+.5)*every*dir
        if(d-radius-rim<a||d+radius+rim>z)continue
        const disc=(r:number,lift:number,tone:string)=>{
          for(let j=0;j<parts;j++){
            const at=(k:number)=>d-r*Math.cos(k*Math.PI/parts)
            const tall=(e:number)=>Math.sqrt(Math.max(0,r*r-(e-d)**2))
            b.sweep(mat,at(j),at(j+1),(lift?[0,.5,1]:[0,1]).map(h=>[face+lift*sign,h]),tone,tile,9,undefined,
              (e,_x,y)=>shade(y)*light(e),false,undefined,origin,(e,_x,h)=>floor+h*Math.max(.001,tall(e)))
          }
        }
        disc(radius+rim,0,rimColor)
        disc(radius,.004,colors[((i%colors.length)+colors.length)%colors.length])
      }
    }
  })
}
