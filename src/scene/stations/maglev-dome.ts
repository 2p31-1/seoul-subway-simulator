import {PI} from '../geometry.ts'
import type {Shed} from './arex-parts.ts'
import {bar,spot,type Spot} from './arex-hall-parts.ts'

// The transportation centre around the Terminal 1 stop. A silver tiled shell
// with a band of green glazing over the guideway and a glass crown on raking
// legs. Plan from the surveyed outline, heights estimated from photos 55733
// to 55735, 52922 and 42751.
const GROUND=-7.3,TOP=31
const PEAK:[number,number]=[2,2]
const hall:[number,number][]=[
  [75,2],[74,17],[66,38],[41,40],[17,50],[-4,62],[-22,63],[-84,87],[-94,86],[-81,47],[-76,12],
  [-76,2],[-79,-22],[-86,-53],[-94,-82],[-87,-82],[-23,-54],[-6,-55],[9,-47],[36,-40],[56,-36],[67,-35],[73,-19],
]
/** The low roofs on either side, as rows of [t from, t to, q, height]. */
const wings=[
  [[-22,-2,56,9],[-20,2,100,7],[-16,6,140,5.5],[-6,14,200,3],[0,18,250,-1]],
  [[-24,-5,-50,9],[-24,-5,-92,7],[-20,-3,-130,5.5],[-12,3,-188,3],[-9,8,-250,-1]],
]
const silver=[0xaab1b7,0x9fa7ad,0xb5bcc1],green=[0x7f9a91,0x88a398]

/** Where the outline lies in the direction e, seen from the peak. */
function reach(e:number){
  const x=Math.cos(e),y=Math.sin(e)
  let far=0
  for(let i=0;i<hall.length;i++){
    const [a,b]=hall[i],[c,d]=hall[(i+1)%hall.length]
    const px=a-PEAK[0],py=b-PEAK[1],sx=c-a,sy=d-b,det=x*sy-y*sx
    if(Math.abs(det)<1e-9)continue
    const u=(px*sy-py*sx)/det,v=(px*y-py*x)/det
    if(u>0&&v>=-1e-6&&v<=1+1e-6)far=Math.max(far,u)
  }
  return far
}

type Plane=[q:number,y:number,limit:number]
/** Takes a convex passage along the track out of a convex panel. */
function outside(piece:Spot[],planes:Plane[]):Spot[][]{
  const out:Spot[][]=[]
  let rest=piece
  for(const [nq,ny,limit] of planes){
    const over=(p:Spot)=>p[1]*nq+p[2]*ny-limit
    const cut=(sign:number)=>rest.flatMap((p,i)=>{
      const o=rest[(i+1)%rest.length],a=over(p)*sign,b=over(o)*sign
      const kept:Spot[]=a>=0?[p]:[]
      if((a>=0)!==(b>=0)){const k=a/(a-b);kept.push([p[0]+(o[0]-p[0])*k,p[1]+(o[1]-p[1])*k,p[2]+(o[2]-p[2])*k])}
      return kept
    })
    const away=cut(1)
    if(away.length>2)out.push(away)
    rest=cut(-1)
    if(rest.length<3)break
  }
  return out
}

export function terminalDome(s:Shed){
  const {b,gap}=s
  const patch=(key:string,line:Spot[],color:number)=>{
    const p=line.map(q=>spot(s,q))
    for(let i=1;i+1<p.length;i+=2)b.quad(key,p[0],p[i],p[i+1],p[Math.min(i+2,p.length-1)],color)
  }
  // Two mouths, an arch over each guideway (photos 55734 and 55735).
  const half=4.6,foot=-1.4,rise=8.2,n=10
  const arch=(c:number,k=1):[number,number][]=>Array.from({length:n+1},(_,i)=>{
    const e=PI*i/n
    return [c+half*k*Math.cos(e),foot+rise*k*Math.sin(e)]
  })
  const centres=[-.65,gap+.65]
  const mouths=centres.map(c=>{
    const line=arch(c),planes:Plane[]=line.slice(1).map(([q,y],i)=>{
      const [u,v]=line[i],nq=y-v,ny=u-q,l=Math.hypot(nq,ny)
      return [nq/l,ny/l,(q*nq+y*ny)/l]
    })
    planes.push([0,-1,-foot])
    return planes
  })
  const clear=(piece:Spot[])=>mouths.reduce((all,planes)=>all.flatMap(p=>outside(p,planes)),[piece])

  const spokes=72,rings=20
  // Every other ring is turned by half a tile, so the tiles are diamonds.
  const at=(i:number,j:number):Spot=>{
    const e=2*PI*i/spokes,r=reach(e),turn=PI/2*j/rings
    // Full over the guideway, sweeping out like a tent to the flanks.
    const front=Math.max(0,Math.cos(e))**2,p=1.85-.6*front
    return [PEAK[0]+r*Math.sin(turn)*Math.cos(e),PEAK[1]+r*Math.sin(turn)*Math.sin(e),GROUND+(TOP-GROUND)*Math.cos(turn)**p]
  }
  for(let j=1;j<=rings;j++)for(let k=0;k<spokes;k++){
    const i=k+(j-1)%2/2,e=2*PI*i/spokes,wide=Math.abs(Math.atan2(Math.sin(e),Math.cos(e)))
    const glazed=j>5&&j<13-Math.max(0,wide-.75)*9&&wide<1.2
    const tile=[at(i,j-1),at(i-.5,j)]
    if(j<rings)tile.push(at(i,j+1))
    tile.push(at(i+.5,j))
    const colour=glazed?green[k%2]:silver[(k+j)%3]
    const mouth=wide<.5&&j>11
    for(const piece of mouth?clear(tile):[tile])patch('paint',piece,colour)
  }
  // Pale lining and floor of the hall, seen from the platforms through the
  // glazing. Unlit, as the shell keeps the daylight out.
  const inner=(i:number,j:number):Spot=>{const [t,q,y]=at(i*2,j*2);return [t*.97+PEAK[0]*.03,q*.97+PEAK[1]*.03,y-.7]}
  for(let i=0;i<spokes/2;i++)for(let j=0;j<rings/2;j++){
    const e=4*PI*(i+.5)/spokes,wide=Math.abs(Math.atan2(Math.sin(e),Math.cos(e)))
    const cell=j?[inner(i,j),inner(i,j+1),inner(i+1,j+1),inner(i+1,j)]:[inner(i,0),inner(i,1),inner(i+1,1)]
    const glass=wide<1.2&&j>2&&j<6
    const colour=glass?[0xe4eae8,0xdbe3e0][(i+j)%2]:[0xb3b6b5,0xaaaead][(i+j)%2]
    // Two layers of pale tubes with braces between them cross the glazing
    // (photos 1005, 20494 and 52908). Drawn as flat unlit strips.
    if(glass){
      const n=3,[p,q,r,o]=cell
      const on=(x:number,y:number,deep:number):Spot=>{
        const c=[0,1,2].map(k=>(p[k]*(1-y)+q[k]*y)*(1-x)+(o[k]*(1-y)+r[k]*y)*x)
        return [c[0]*(1-deep)+PEAK[0]*deep,c[1]*(1-deep)+PEAK[1]*deep,c[2]-.2-deep*18]
      }
      const strip=(a:Spot,z:Spot,w:number,color:number)=>{
        // Turned to the platform below, so that the tubes keep their width.
        const mid=a.map((v,k)=>(v+z[k])/2),eye=[-mid[0],6-mid[1],1.6-mid[2]],run=z.map((v,k)=>v-a[k])
        const side=[run[1]*eye[2]-run[2]*eye[1],run[2]*eye[0]-run[0]*eye[2],run[0]*eye[1]-run[1]*eye[0]]
        const l=w/2/Math.hypot(...side),t=(v:Spot,m:number)=>v.map((x,k)=>x+side[k]*l*m) as Spot
        patch('light',[t(a,-1),t(a,1),t(z,1),t(z,-1)],color)
      }
      for(let u=0;u<n;u++)for(let v=0;v<n;v++){
        const at=(x:number,y:number,deep:number)=>on((u+x)/n,(v+y)/n,deep)
        strip(at(0,0,.01),at(1,0,.01),.12,0x8d9596);strip(at(0,0,.01),at(0,1,.01),.12,0x8d9596)
        strip(at(0,.5,.07),at(1,.5,.07),.26,0x9aa1a2);strip(at(.5,0,.07),at(.5,1,.07),.2,0xa7adad)
        for(const [x,y] of [[0,0],[1,1],[0,1]])strip(at(x,y,.012),at(.5,.5,.07),.13,0x7a8283)
      }
    }
    for(const piece of wide<.5&&j>4?clear(cell):[cell])patch('light',piece,colour)
  }
  for(let i=0;i<spokes/2;i++){
    const rim=(k:number):Spot=>{
      const e=4*PI*k/spokes,p=1.85-.6*Math.max(0,Math.cos(e))**2
      const r=reach(e)*.97*Math.sin(Math.acos(((foot-GROUND)/(TOP-GROUND))**(1/p)))
      return [PEAK[0]+r*Math.cos(e),PEAK[1]+r*Math.sin(e),foot]
    }
    patch('light',[[PEAK[0],PEAK[1],foot],rim(i),rim(i+1)],0x8f9392)
  }
  // A white collar stands proud of the tiles around each mouth.
  for(const c of centres){
    const line=arch(c),collar=arch(c,1.07)
    for(let i=0;i<n;i++){
      const [q,y]=line[i],[u,v]=line[i+1],[g,h]=collar[i],[k,l]=collar[i+1]
      patch('paint',[[56,g,h],[78,g,h],[78,k,l],[56,k,l]],0xdfe3e3)
      patch('paint',[[78,g,h],[78,q,y],[78,u,v],[78,k,l]],0xeef0ef)
    }
  }
  // Low roofs reach out over the forecourt on both sides.
  for(const rows of wings)for(let i=1;i<rows.length;i++){
    const [a,z,q,y]=rows[i-1],[u,v,w,h]=rows[i],mid=(a+z)/2,next=(u+v)/2
    patch('paint',[[a,q,y-2.5],[mid,q,y],[next,w,h],[u,w,h-2.5]],silver[i%2])
    patch('paint',[[mid,q,y],[z,q,y-2.5],[v,w,h-2.5],[next,w,h]],silver[1+i%2])
    for(const t of [u,v])bar(s,[t,w,GROUND],[t,w,h-2.5],.35,0xd9dcdd)
  }
  // Glass crown: a shallow bowl on four legs that lean outwards.
  const ring=(k:number,r:number,y:number):Spot=>[PEAK[0]+r*Math.cos(PI*k/12),PEAK[1]+r*Math.sin(PI*k/12),y]
  const bowl:[number,number][]=[[3.4,TOP+4.6],[7.4,TOP+6.6],[10.2,TOP+9.2],[9.6,TOP+9.8],[0,TOP+10.8]]
  for(let k=0;k<24;k++)for(let j=1;j<bowl.length;j++){
    const [r,y]=bowl[j-1],[u,v]=bowl[j]
    patch('paint',[ring(k,r,y),ring(k+1,r,y),ring(k+1,u,v),ring(k,u,v)],j===3?0xe4e8e8:green[k%2])
  }
  for(let k=0;k<24;k++)patch('paint',[[PEAK[0],PEAK[1],TOP+4.4],ring(k,3.4,TOP+4.6),ring(k+1,3.4,TOP+4.6)],green[1])
  for(let k=3;k<24;k+=6)b.rod('paint',spot(s,ring(k,11.5,TOP-1.4)),spot(s,ring(k,7.2,TOP+7.2)),.8,0xe6e9ea)
}
