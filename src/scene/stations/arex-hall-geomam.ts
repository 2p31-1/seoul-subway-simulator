import {across,along,barrel,type Shed} from './arex-parts.ts'
import {bar,front,ground,mass,panel,pillar,sheet,title,type Spot} from './arex-hall-parts.ts'

// Geomam headhouse. Two raised ribbed shells sit on the barrel roof either
// side of a green glass gap with zigzag braces. A wave of standing-seam metal
// covers the entrance on the plaza to the south. Drawn from three front
// photographs. The depth of the entrance hall is an estimate.
const silver=0xb8bdc2,seam=0x969ea4,glass=0x31564f
export function geomamHall(s:Shed){
  const {gap}=s,c=gap/2,r=c+3.2
  const lift=1.5,points=barrel(c,r+.55,.15,9.35+lift,2.8,26)
  const deck=2.6
  const low=(y:number)=>Math.max(0,1-(y-deck)/(9.5+lift-deck))
  const upper=points.map((_,i)=>i).filter(i=>points[i][1]>deck)
  const outer=(y:number)=>12.5+15.5*low(y)**1.15,inner=(y:number)=>4.3+3.4*low(y)
  for(const k of [-1,1]){
    for(let n=1;n<upper.length;n++){
      const [q,y]=points[upper[n-1]],[u,h]=points[upper[n]]
      const at=(t:number,v:number,w:number):Spot=>[k*t,v,w]
      panel(s,'base',at(inner(y),q,y),at(outer(y),q,y),at(outer(h),u,h),at(inner(h),u,h),silver)
      // Closed edges down to the main roof.
      const drop=([q,y]:[number,number]):[number,number]=>[q+(c-q)*.05,y-lift*(.25+.75*(1-low(y)))-.3]
      const [qq,yy]=drop([q,y]),[uu,hh]=drop([u,h])
      for(const edge of [inner,outer])
        panel(s,'base',at(edge(y),q,y),at(edge(h),u,h),at(edge(h),uu,hh),at(edge(y),qq,yy),0xd2d6d8)
      for(let j=0;j<=16;j++){
        const t=5+j*1.45
        if(t>outer(Math.max(y,h))||t<inner(Math.min(y,h)))continue
        bar(s,at(t,q,y+.03),at(t,u,h+.03),.035,seam)
      }
      if(k<0)continue
      panel(s,'base',[-inner(y),q,y-.45],[inner(y),q,y-.45],[inner(h),u,h-.45],[-inner(h),u,h-.45],glass)
    }
  }
  // White zigzag braces across the glass on both flanks.
  for(const flank of [upper.slice(0,8),upper.slice(-8).reverse()])for(let n=2;n<flank.length;n+=2){
    const a=points[flank[n-2]],b=points[flank[n]]
    for(const k of [-1,1]){
      bar(s,[k*inner(b[1]),b[0],b[1]-.2],[0,a[0],a[1]-.2],.15,0xe6e8e8)
      bar(s,[k*inner(b[1]),b[0],b[1]-.2],[0,b[0],b[1]-.2],.07,0xe6e8e8)
    }
  }
  // Wave canopy and the hall below it, on the south side.
  const wall=c-r-.35,tip=wall-13.5,y0=ground(s,0,tip),n=24,m=4,reach=44
  const roof=(i:number,j:number):Spot=>{
    const t=-reach+2*reach*i/n,w=j/m,span=(t/reach)**2
    const y=1.9-(1.9-y0-4.7)*w**1.7-(1.6*span+.8*span*span)*w
    return [t,wall+(tip+3.4*span-wall)*w,y]
  }
  sheet(s,'base',n,m,roof,silver)
  for(let i=0;i<=n*2;i++)for(let j=0;j<m;j++){
    const p=roof(i/2,j),q=roof(i/2,j+1)
    bar(s,[p[0],p[1],p[2]+.04],[q[0],q[1],q[2]+.04],.035,seam)
  }
  for(let i=0;i<n;i++){
    const p=roof(i,m),q=roof(i+1,m)
    panel(s,'base',p,q,[q[0],q[1],q[2]-.62],[p[0],p[1],p[2]-.62],0xd0d4d6)
    panel(s,'base',[p[0],p[1],p[2]-.62],[q[0],q[1],q[2]-.62],[q[0],wall,q[2]-.3],[p[0],wall,p[2]-.3],0xcfd1cf)
  }
  const face=tip+5.2
  front(s,-15,15,face,y0,y0+3.75,1.4,0x4f7a74,0x70787a)
  for(const k of [-1,1]){
    panel(s,'base',[k*15,face,y0-.4],[k*36,face+1.4,y0-.4],[k*36,face+1.4,y0+3],[k*15,face,y0+3.75],0xc9cbc8)
    panel(s,'base',[k*36,face+1.4,y0-.4],[k*36,wall,y0-.4],[k*36,wall,y0+3.4],[k*36,face+1.4,y0+3],0xc9cbc8)
    for(const t of [5,15,25])pillar(s,'paint',k*t,tip+1.7+3.4*(t/reach)**2,y0-.2,y0+4-1.7*(t/reach)**2,.27,0xe0e1df)
  }
  mass(s,'granite',0,tip+2.4,y0-.14,7,.3,60,0xb1ada5)
  s.b.sweep('cement',...[along(s,-52),along(s,52)].sort((p,q)=>p-q) as [number,number],[[across(s,wall)-.02,y0-.4],[across(s,wall)-.02,1.9]],0xb4b5b0,2)
  title(s,0,tip-.12,y0+5.15,7.6,-1)
}
