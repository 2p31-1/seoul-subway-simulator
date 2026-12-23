import {MeshBasicMaterial} from 'three'
import {daylight} from '../airport-stations.ts'
import {tint,type ProfilePoint,type Shade} from '../geometry.ts'
import {across,along,type Shed} from './arex-parts.ts'
import {bar,mass,panel,pillar,type Spot} from './arex-hall-parts.ts'

// Incheon Int'l Airport Terminal 1 (A10). Both islands stand in one tall
// room under a waffle slab, with free-standing air drums and head boxes over
// the doors that stop short of the slab (photos 24760, 27988 and 28488).
// Towards Seoul the slab gives way to a glazed lattice vault (25730, 28852
// and 24142). The express island lies 4 to 12 m beyond the near track in
// OSM. Height, extent and position of the vault are estimates.
const west=-11.6,road=-5,edge=-6.65
/** Vault: from, to, its springing lines, their height and the rise. */
export const vault={from:-61,to:-28,near:-7.6,far:10.7,low:6.9,rise:5.1}
export const underVault=(t:number,margin=0)=>t>vault.from-margin&&t<vault.to+margin
const concrete=0x9c9a94

export function terminalHall(s:Shed,roof:number,wells:[number,number][],centre:number){
  const {b,f,gap}=s,half=s.st.half,east=gap+2.48
  if(!b.kit.has(daylight))b.kit.set(daylight,new MeshBasicMaterial({color:0xc5e7ff}))
  const run=(key:string,from:number,to:number,line:ProfilePoint[],color:Shade,step=6.5,tile=1)=>{
    if(to-from<.05)return
    const [a,z]=[along(s,from),along(s,to)].sort((p,q)=>p-q)
    b.sweep(key,a,z,line.map(([q,y,k]):ProfilePoint=>[across(s,q),y,k??1]),color,tile,step)
  }
  // Slab, ribs and rafters, leaving out the vault and the stair openings.
  const high=roof+.42,pitch=1.55,cells=Math.round((east-west)/pitch),bay=(east-west)/cells
  const solid=(t:number,q:number)=>!underVault(t)&&!(Math.abs(q-centre)<1.5&&wells.some(([p,o])=>t>p&&t<o))
  const breaks=[-half,vault.from,vault.to,...wells.flat(),half].sort((p,q)=>p-q)
  const lanes:[number,number][]=[[west,centre-1.5],[centre-1.5,centre+1.5],[centre+1.5,east]]
  for(let i=1;i<breaks.length;i++){
    const [from,to]=[breaks[i-1],breaks[i]],t=(from+to)/2
    if(to-from<.05)continue
    for(const [l,r] of lanes)if(solid(t,(l+r)/2))
      run('light',from,to,[[l,high],[(l+r)/2,high,.93],[r,high]],tint(concrete,.36))
    for(let k=0;k<=cells;k++){
      const q=west+k*bay
      if(solid(t,q))run('light',from,to,[[q-.17,high,.5],[q-.11,roof],[q+.11,roof],[q+.17,high,.5]],tint(concrete,.6),13)
    }
  }
  for(let t=-half+.6;t<half;t+=pitch){
    if(underVault(t,.1))continue
    const whole=solid(t,centre)
    for(const [l,r] of whole?[[west,east]]:[lanes[0],lanes[2]])mass(s,'light',t,(l+r)/2,(roof+high)/2,r-l,high-roof,.22,tint(concrete,.54))
  }
  // Head box over the doors, with a flat lid at eye level from above.
  for(const [q,k] of [[s.st.edge,1],[gap-s.st.edge,-1]])
    run('paint',-half,half,[[q+k*.31,f+2.94],[q+k*.31,f+3.42],[q-k*.12,f+3.42],[q-k*.12,f+2.94]],0xa9adb0)

  // Second road and the express island, with no doors on this side.
  run('bed',-half,half,[[edge,-.41],[-2.4,-.41]],0x4f4e4c,8,2.8)
  for(const o of [-.75,.75]){
    run('grime',-half,half,[[road+o-.06,-.15],[road+o-.03,-.013],[road+o+.03,-.013],[road+o+.06,-.15]],0x724c36)
    run('chrome',-half,half,[[road+o-.033,-.013],[road+o,0],[road+o+.033,-.013]],0xd7c9b5)
  }
  run('cement',-half,half,[[edge,-.41],[edge,f-.16]],0x8b8983,6.5,2)
  run('paving',-half,half,[[edge,f-.16,.6],[edge,f],[west,f]],0xaaa69d,6.5,1.2)
  run('bumps',-half,half,[[edge-.9,f+.012],[edge-.6,f+.012]],0xf0c26a,6.5,.3)
  run('cement',-half,half,[[west,f,.5],[west,roof,.3],[west,high,.2]],0x77766f,6.5,2.4)
  for(let t=-half+4;t<half;t+=8)if(Math.abs(t-3)>7)pillar(s,'paint',t,-8.35,f,roof,.42,0xb9b5aa)
  mass(s,'cement',3,-9.2,(f+roof)/2,3.6,roof-f,11,0xa5a197)
  // Poles between the roads carry the wire of the second one and, under the
  // vault, the clamps of the near one, which fall every 10 m from the middle.
  for(let t=-Math.floor(half/10)*10;t<half;t+=10){
    pillar(s,'steel',t,-2.62,-.4,6.5,.085,0xa3a7a8)
    if(underVault(t))bar(s,[t,-2.62,6.42],[t,.3,6.42],.09,0x9da1a3,'steel')
    bar(s,[t,-2.62,5.05],[t,road,5.05],.09,0x9da1a3,'steel')
    for(let k=0;k<3;k++)pillar(s,'base',t,-3.2-k*.13,4.98,5.12,.07,0x5f4b40)
  }
  run('steel',-half,half,[[road-.03,4.97],[road+.03,4.97]],0x966344)

  // Lattice vault between two concrete bands with round holes.
  const {from,to,near,far,low,rise}=vault,m=(near+far)/2,w=(far-near)/2,n=16
  const at=(t:number,u:number,k=1):Spot=>{const e=Math.PI*(1-u);return [t,m+w*k*Math.cos(e),low+rise*k*Math.sin(e)**.86]}
  for(const [q,k] of [[near,1],[far,-1]]){
    run('light',from,to,[[q-k*.5,roof-.75,.55],[q,roof-.75,.6],[q+k*.12,roof-.1,.9],[q,low+.05,1]],tint(concrete,.62))
    for(let t=from+3;t<to;t+=6)mass(s,'light',t,q+k*.09,roof-.2,.02,.24,.5,0x33312d)
  }
  // Low ceilings over the recesses behind both bands.
  run('light',from,to,[[west,roof-.7],[near-.4,roof-.7]],tint(concrete,.3))
  run('light',from,to,[[far+.4,roof],[east,roof]],tint(concrete,.36))
  for(let i=0;i<n;i++){
    const u=i/n,v=(i+1)/n
    panel(s,daylight,at(from,u),at(to,u),at(to,v),at(from,v),0xffffff)
  }
  const strip=(t:number,u:number,o:number,v:number,k:number,wide:number,color:number)=>
    panel(s,'light',at(t-wide,u,k),at(t+wide,u,k),at(o+wide,v,k),at(o-wide,v,k),color)
  const lean=11,step=lean*2/n
  for(const [k,wide,color] of [[.985,.07,0x7d7a72],[.92,.095,0xb3afa3]] as const)
    for(const o of [-1,1])for(let t=from-lean;t<to+lean;t+=step)for(let i=0;i<n;i++){
      const p=t+(k<.95?step/2:0)+o*lean*(i/n-.5)*2,q=p+o*lean*2/n
      if(Math.min(p,q)>=from&&Math.max(p,q)<=to)strip(p,i/n,q,(i+1)/n,k,wide,color)
    }
  // Struts from every other outer node to the inner nodes beside it. With
  // the bars one bay apart both layers cross at the same t.
  for(let k=1;from+k*step<to;k++)for(let i=1+k%2;i<n;i+=2)for(const o of [-1,1]){
    const t=from+k*step,a=at(t,i/n,.985),[u,v]=[at(t,i/n,.92),at(t,(i+o)/n,.92)],z=[t,(u[1]+v[1])/2,(u[2]+v[2])/2],w=.045
    panel(s,'light',[t-w,a[1],a[2]],[t+w,a[1],a[2]],[t+w,z[1],z[2]],[t-w,z[1],z[2]],0x8f8b81)
  }
  for(let i=1;i<n;i++){
    const [,q,y]=at(0,i/n,.95)
    run('light',from,to,[[q-.05,y],[q+.05,y]],0x99968c,33)
  }
  // Travelling cradle on its two rails.
  for(const u of [.3,.7])bar(s,at(from,u,.9),at(to,u,.9),.09,0x6d6b66)
  const cradle=(from+to)/2-4,[,l,h]=at(0,.3,.88),r=at(0,.7,.88)[1]
  for(const o of [-.55,.55]){
    for(const y of [h,h-.8])bar(s,[cradle+o,l-.5,y],[cradle+o,r+.5,y],.07,0xb9b4a6)
    for(let i=0;i<8;i++){
      const [p,q]=[i,i+1].map(j=>l+(r-l)*j/8)
      bar(s,[cradle+o,p,i%2?h:h-.8],[cradle+o,q,i%2?h-.8:h],.04,0xb9b4a6)
    }
  }
  for(const q of [l-.5,r+.5])mass(s,'paint',cradle,q,h-.4,.45,1,1.5,0xb9b4a6)
  mass(s,'paint',cradle,m,h+.55,.75,1.3,.75,0x3c5f86)
  for(const o of [-1,1])mass(s,'paint',cradle,m+o*.75,h+.15,.5,.8,.8,0x9a968a)
  // End walls of the vault above the slab.
  for(const t of [from,to])for(let i=0;i<n;i++){
    const [,q,y]=at(t,i/n),[,v,x]=at(t,(i+1)/n)
    panel(s,'light',[t,q,roof],[t,v,roof],[t,v,x],[t,q,y],tint(concrete,.5))
  }
  for(const t of [-half,half]){
    const k=t<0?1:-1
    panel(s,'cement',[t,west,-.41],[t,-7.5,-.41],[t,-7.5,high],[t,west,high],0x77766f,2)
    panel(s,'cement',[t,-7.5,5.1],[t,east,5.1],[t,east,high],[t,-7.5,high],0x77766f,2)
    panel(s,'rubber',[t-k*.3,-7.5,-.41],[t-k*.3,-2.4,-.41],[t-k*.3,-2.4,5.1],[t-k*.3,-7.5,5.1],0x0b0c0d)
  }
}
