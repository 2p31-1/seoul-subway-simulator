import * as T from 'three'
import type {Batch} from '../geometry.ts'
import rows from '../../seoul/plastic-seats.json' with {type:'json'}

// Moulded plastic seats in rings around island columns of lines 3 and 4. Colours were read from the
// photographs listed in docs/seoul-line34-platforms.md. Sizes and the choice
// of columns are estimates.
type Row={route:string,ids:string[],ring?:string[],plinth?:string,top?:string,bands?:[number,number,string][],steel?:[number,number,number][],octagon?:boolean}
/** `bands` are painted or tiled hoops: height above the platform, depth, colour.
 * `steel` lists metal collars: height, depth, projection from the column. */
export type Seats=Readonly<{ring?:number[],plinth:number,top:number,bands:[number,number,number][],steel:readonly [number,number,number][],octagon:boolean}>
const hex=(s='#8f9194')=>parseInt(s.slice(1),16)
const known=new Map<string,Seats>()
for(const r of rows as unknown as Row[])for(const id of r.ids)known.set(r.route+'/'+id,{
  ring:r.ring?.map(s=>hex(s)),plinth:hex(r.plinth),top:hex(r.top),bands:(r.bands??[]).map(([y,h,c])=>[y,h,hex(c)]),steel:r.steel??[],octagon:!!r.octagon
})
export const plasticSeats=(route:string,id:string)=>known.get(route+'/'+id)

/** Bucket shell facing +z with its pan at y=0, about 0.43 m wide. */
const shell=(()=>{
  const side=[[-.235,.41],[-.2,.25],[-.145,.08],[-.05,.005],[.12,.02],[.21,-.02]],across=[-1,-.55,.55,1]
  const p:number[]=[],i:number[]=[]
  side.forEach(([z,y],n)=>across.forEach(u=>{
    // The rim is rolled forward on the back and upward on the pan.
    const rim=Math.abs(u)===1?1:0,back=n<3?1:0
    p.push(u*(n===0?.17:n===5?.19:.215),y+rim*(1-back)*.045,z+rim*back*.05)
  }))
  for(let n=0;n<side.length-1;n++)for(let m=0;m<across.length-1;m++){
    const a=n*4+m
    i.push(a,a+4,a+1,a+1,a+4,a+5)
  }
  const g=new T.BufferGeometry()
  g.setAttribute('position',new T.Float32BufferAttribute(p,3))
  g.setAttribute('uv',new T.Float32BufferAttribute(new Array(p.length/3*2).fill(0),2))
  g.setIndex(i);g.computeVertexNormals()
  return g
})()
const seat=(b:Batch,d:number,x:number,y:number,turn:number,color:number)=>{
  b.place(shell,'paint',d,x,y,1,1,1,color,turn)
}

export const ringRadius=(column:number)=>column+.56
/** Round plinth with a steel rim around a column of the given radius. */
export function ringSeats(b:Batch,s:Seats,ring:number[],d:number,x:number,f:number,column:number){
  const r=ringRadius(column),bare=!ring.length
  b.pole('base',d,x,f+.13,r-.1,.26,s.plinth)
  b.pole('steel',d,x,f+.285,r,.05,bare?s.top:0xa9adae)
  b.pole(bare?'steel':'base',d,x,f+.314,r-.05,.012,s.top)
  if(bare)return
  const n=8
  for(let i=0;i<n;i++){
    const t=2*Math.PI*(i+.5)/n,q=column+.3
    seat(b,d+q*Math.cos(t),x+q*Math.sin(t),f+.4,-t,ring[i%ring.length])
    b.box('steel',d+q*Math.cos(t),x+q*Math.sin(t),f+.355,.09,.08,.09,0x4c4f52)
  }
}

const eight=new T.CylinderGeometry(1,1,1,8,1).rotateY(Math.PI/8),taper=new T.CylinderGeometry(.62,1,1,8,1).rotateY(Math.PI/8)
/** Gyeongbokgung: eight-sided stone seat with a timber rim and backrest. */
export function octagonBench(b:Batch,d:number,x:number,f:number){
  const ring=(shape:T.BufferGeometry,key:string,y:number,r:number,h:number,c:number)=>b.place(shape,key,d,x,f+y,r,h,r,c)
  ring(eight,'steel',.04,.86,.08,0x9b9d9e)
  ring(eight,'base',.22,.84,.28,0xd9d5ca)
  ring(eight,'paint',.4,1.06,.08,0x6b3123)
  ring(eight,'base',.442,.84,.012,0xd9cfb8)
  ring(taper,'paint',.66,.46,.42,0x6b3123)
  b.pole('steel',d,x,f+1.5,.035,1.3,0xb9bcbd)
}
