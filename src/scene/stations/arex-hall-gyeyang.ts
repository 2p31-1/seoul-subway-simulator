import {along,across,turnOf,type Point,type Shed} from './arex-parts.ts'
import {bar,front,ground,mass,panel,pillar,sheet,title,type Spot} from './arex-hall-parts.ts'

// Gyeyang headhouse on the plaza south of the tracks. The Incheon Line 1
// platforms lie between it and the airport railway under a second roof of
// the same height. Two drum towers with green glass heads frame a white
// curved fascia. Sizes are read from the front photographs.
const white=0xe2e4e3,silver=0xc3c9cc,glass=0x6f9f9c
const middle=-26.6,half=11.6,face=-44
export function gyeyangHall(s:Shed){
  const {b,f}=s
  const x=(q:number)=>across(s,q)
  const run=(key:string,u:number,v:number,points:Point[],color:number,tile=1)=>{
    const p=points.map(([q,y]):Point=>[x(q),y])
    b.sweep(key,u,v,turnOf(s)>0?p:p.reverse(),color,tile)
  }
  // The model of Incheon Line 1 brings its own platforms.
  if(!s.seat){
    // Roof and side walls of the Incheon Line 1 platforms. OSM 94974929 puts
    // the building 36 m behind and 150 m ahead of the centre of this station.
    const [a,z]=[along(s,-36),along(s,150)].sort((p,q)=>p-q)
    const top=(q:number)=>f+3.72+3.35*(1-((q-middle)/half)**2)
    const arch=Array.from({length:13},(_,i):Point=>{
      const q=middle-half+2*half*i/12
      return [q,top(q)]
    })
    run('base',a,z,arch,silver)
    for(const end of [a,z])for(let i=1;i<arch.length;i++)
      b.rod('paint',b.coord(end,x(arch[i-1][0]),arch[i-1][1]),b.coord(end,x(arch[i][0]),arch[i][1]),.16,white)
    for(const k of [-1,1]){
      const q=middle+k*half,edge=middle+k*3
      run('base',a,z,[[q,-1.3],[q,f+1.1]],white)
      run('glass',a,z,[[q,f+1.1],[q,f+3.2]],0x9fcfc4)
      run('base',a,z,[[q,f+3.2],[q,f+3.8]],white)
      for(const y of [1.1,2.1,3.2])run('paint',a,z,[[q+k*.06,f+y-.04],[q+k*.06,f+y+.04]],white)
      const n=Math.round((z-a)/2.9)
      for(let i=0;i<=n;i++)b.box('paint',a+(z-a)*i/n,x(q),f+2.15,.13,2.1,.1,white)
      run('cement',a,z,[[edge,-.45],[edge,f],[q-k*.1,f],[q-k*.1,-1.3]],0xc5c6c2,2)
    }
  }
  // Lower storey under both platforms, flush with the plaza.
  const y0=ground(s,0,face-6),deck=y0+4.75
  const wing=(u:number,v:number)=>{
    run('base',Math.min(along(s,u),along(s,v)),Math.max(along(s,u),along(s,v)),[[face+1.4,y0-.6],[face+1.4,deck]],0xd6d8d6)
    run('base',Math.min(along(s,u),along(s,v)),Math.max(along(s,u),along(s,v)),[[face+1.4,deck+.02],[middle-half,deck+.02]],0xc3c5c3)
    for(let t=u+3;t<v-1;t+=6.4){
      mass(s,'base',t,face+1.36,y0+1.9,.08,1.5,3.1,0x3d5559)
      for(const o of [-1.55,0,1.55])mass(s,'paint',t+o,face+1.32,y0+1.9,.08,1.5,.08,white)
    }
  }
  wing(-36,-10.6);wing(10.6,36)
  // Rounded aluminium canopy along the whole front.
  const lip:Point[]=[[face+1.6,deck+.35],[face-4.6,deck+.35],[face-5.2,deck+.24],[face-5.45,deck-.05],[face-5.2,deck-.34],[face-4.6,deck-.45],[face+1.6,deck-.45]]
  const end=[along(s,-36.5),along(s,36.5)].sort((p,q)=>p-q)
  run('base',end[0],end[1],lip,silver)
  for(const t of [-36.5,36.5])
    panel(s,'base',[t,lip[0][0],deck+.35],[t,face-4.9,deck+.3],[t,face-4.9,deck-.4],[t,lip[0][0],deck-.45],silver)
  // Doors between broad round columns.
  front(s,-10.4,10.4,face+2.6,y0,deck-.45,1.3,0x587876,0x6d7577)
  for(const t of [-10.5,10.5])panel(s,'base',[t,face+2.6,y0],[t,face-.8,y0],[t,face-.8,deck-.4],[t,face+2.6,deck-.4],0xd6d8d6)
  for(const t of [-4,4])pillar(s,'paint',t,face-2.4,y0-.2,deck-.4,.72,white)
  mass(s,'base',0,face-1.8,y0-.13,9.4,.3,40,0xb4b1aa)
  // Glass front with a shallow curve, then the hanging white fascia.
  const crown=f+9.1,drop=(t:number)=>f+5.4-1.5*(1-(t/15)**2),bow=(t:number)=>face-1.7*(1-(t/15)**2)
  const n=10
  for(let i=0;i<n;i++){
    const t=-15+3*i,u=t+3
    panel(s,'glass',[t,face,deck+.35],[u,face,deck+.35],[u,face,f+5.5],[t,face,f+5.5],glass)
    mass(s,'paint',t,face-.04,(deck+f+5.5)/2,.12,f+5.1-deck,.09,0xd2dad9)
    const at=(t:number,y:number):Spot=>[t,bow(t),y]
    panel(s,'base',at(t,drop(t)),at(u,drop(u)),at(u,crown),at(t,crown),white)
    panel(s,'base',at(t,drop(t)),at(u,drop(u)),[u,face+.3,drop(u)],[t,face+.3,drop(t)],0xb9bebf)
    for(let j=0;j<4;j++){
      const o=t+j*.75
      bar(s,[o,bow(o)-.02,drop(o)],[o,bow(o)-.02,crown],.022,0xb8bec0)
    }
  }
  for(let y=deck+1.6;y<f+4.6;y+=1.25)mass(s,'paint',0,face-.04,y,.12,.07,30,0xd2dad9)
  // Flat roof of the hall over the Incheon platforms.
  sheet(s,'base',n,2,(i,j)=>{
    const t=-15+3*i
    return [t,j?j>1?middle+3:face+3:bow(t),crown+.05]
  },0xb7bdbf)
  for(const t of [-15,15])panel(s,'base',[t,face,f+3],[t,middle+3,f+6],[t,middle+3,crown],[t,face,crown],0xd3d6d6)
  panel(s,'base',[-15,middle+3,f+6],[15,middle+3,f+6],[15,middle+3,crown],[-15,middle+3,crown],0xd3d6d6)
  // Glass pyramid over the middle of the hall.
  const tip:Spot=[0,face+7,crown+2.6],q0=face+2.4,q1=face+11.6
  for(const [p,q] of [[[-5,q0],[5,q0]],[[5,q0],[5,q1]],[[5,q1],[-5,q1]],[[-5,q1],[-5,q0]]] as [Point,Point][]){
    panel(s,'glass',[p[0],p[1],crown],[q[0],q[1],crown],tip,tip,0x7fb0a8)
    bar(s,[p[0],p[1],crown],tip,.07,white)
  }
  for(const k of [-1,1]){
    const t=k*17.6,q=face-.6
    pillar(s,'paint',t,q,deck+.2,f+5.2,2.45,0xdadddd)
    for(const y of [deck+2.6,f+1,f+3.2,f+5.1])pillar(s,'paint',t,q,y,y+.06,2.47,0x9aa1a3)
    pillar(s,'paint',t,q,f+5.2,f+10.2,2.2,0x5d9d92)
    for(const y of [5.2,6.45,7.7,8.95,10.2])pillar(s,'paint',t,q,f+y-.06,f+y+.06,2.26,0xd6e2df)
    for(let i=0;i<12;i++){
      const w=i*Math.PI/6
      mass(s,'paint',t+Math.sin(w)*2.22,q+Math.cos(w)*2.22,f+7.7,.09,5,.09,0xd6e2df)
    }
    // Upswept wing outside each tower.
    panel(s,'base',[k*19.6,face,f+7.2],[k*25.4,face-.6,f+9.4],[k*25.4,face+7,f+9.4],[k*19.6,face+8,f+7.2],0xb9bfc1)
    panel(s,'base',[k*19.6,face,f+9.2],[k*25.4,face-.6,f+9.7],[k*25.4,face+7,f+9.7],[k*19.6,face+8,f+9.2],silver)
    panel(s,'base',[k*19.6,face,f+7.2],[k*25.4,face-.6,f+9.4],[k*25.4,face-.6,f+9.7],[k*19.6,face,f+9.2],white)
    mass(s,'base',k*21.4,face+4,f+5,7,5.4,3.6,0xd6d8d6)
    // Fat silver tube above the ribbon windows of the platform wall.
    const u=k*20,v=k<0?-36:s.seat?36.5:150,p=[along(s,u),along(s,v)].sort((m,n)=>m-n)
    b.pipe('base',p[0],p[1],x(middle-half-.35),f+3.65,.62,silver)
  }
  if(!s.seat)title(s,0,bow(0)-.05,f+7.05,12.5,-1)
}
