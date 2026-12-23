import {cutting,grassEdgeAt,openBankAt,ribTop,ribbedAt,unfencedAt} from './open-bank.ts'
import {stayTowers,viaductRail} from './stations/chowol-viaduct.ts'
import {gonjiamWorks} from './stations/gonjiam-works.ts'
import {bankScrub} from './stations/bank-scrub.ts'
import {darkCut,flatHeadwall,hillLift,openShoulder,orangeArch} from './stations/bubal-arch.ts'
import {roadBox} from './stations/road-boxes.ts'
import {openFields,walledCut} from './stations/sindun.ts'
import {besideNeighbours,neighbourRoads} from './stations/neighbour.ts'
import {depotOpenings,serviceWalk} from './stations/everline-yard.ts'
import {splitSide} from './split-side.ts'
import {gayangSiding,gayangGap} from './gayang.ts'
import {stoneCut} from './stations/pungsan.ts'
import {gwangunCover,gwangunVerge} from './gwangun-verge.ts'
import {heungseonWood} from './heungseon-wood.ts'
import {ulineTowers} from './uline-towers.ts'
import {gyeongchunSpans} from './gyeongchun-spans.ts'
import {depotEnds,onDepotYard,ulineDepot} from './uline-depot.ts'
import {islandPitch,seongsuCell,west,yardCell} from '../seoul/seongsu.ts'
import {junctionTracks} from './seongsu.ts'
import {incheonStart,incheonTrack,incheonGap} from './incheon-terminal.ts'
import {gyeonginSiding,gyeonginBed,getGaebong,gaebongAt,gaebongJunction} from './gyeongin-station.ts'
import {yongsanFlyover} from './yongsan-flyover.ts'
import {yongsanNorthAxes,yongsanNorthYard} from './yongsan-north-yard.ts'
import {uiBore,uiMouth,uiMouths,uiPoints,uiSpacing} from './stations/ui-tunnel.ts'
import {loopWidth} from './nine-loop.ts'
import {seoulTunnel,lineNineShield,earlyBores,boreAt,boreSpacing,borePortal,saetgangCuts,saetgangPortal,sharedArch,cityVaults,sillimCuts,sillimPortal,lineNineVaults} from './seoul-tunnel.ts'
import {boreEnds,boreForm,ringWall,slabTrack as blockSlab} from './bores.ts'
import {goldlineCuts,goldlinePortal,goldlinePower,goldlineSlab,goldlineSplits,goldlineTunnel} from './goldline-tunnel.ts'
import {yeongdeungpoYard} from './yeongdeungpo.ts'
import {guroYard,guroLayout,guroLimits} from './guro-yard.ts'
import {guroJunction,guroBounds,guroViaducts} from './guro-junction.ts'
import {guilTrack,guilLimits} from './guil.ts'
import {oryuYard,oryuSection,oryuLimits} from './oryu-yard.ts'
import {hillBore,mountainLining,mountainPortal,mountainSection} from './mountain-tunnel.ts'
import {loopStation,sharedRoute,spacing} from '../seoul/track-spacing.ts'
import {aerial,hanSupport,overhead,support,supports} from './catenary.ts'
import {hanLayout,hanSiding,onHan} from './han.ts'
import {line1Lineside} from './line1-lineside.ts'
import {dangsanRail,jamsilPales,jamsilRail,pickets} from './stations/line2-rails.ts'
import {centreWalk,slabLine,slabParapet,slabTrack} from './incheon2-track.ts'
import {inTwinBore,twinBores} from './twin-bore.ts'
import {bareEdges,barriers,dangsanWall,verge,grassClump,scrub,trimGrass} from './verge.ts'
import {ballast,trackBed,lineOneSleeper} from './ballast.ts'
import * as T from 'three'
import {platformEnd,platformReach,railCentre,swapLength,switches,turnoutEnd} from './turnout.ts'
import {drawOpenLinks} from './tunnel-links.ts'
import {maglevViaduct} from './stations/maglev-girder.ts'
import {tyreGuide,linearMotor,maglevGuide,guidewayDeck,plinth,powerRail} from './guideway.ts'
import {wayside} from './wayside.ts'
import {Batch,PI,random,tint,type ProfilePoint} from './geometry.ts'
import {canvasMap,latin,type Surfaces} from './materials.ts'
import {clamp,smoothstep} from '../lines.ts'
import {Course,type Platform} from '../course.ts'
import {spans,onTruss,cheongdamRoofEnd,coveredCheongdam} from './bridges.ts'
import {arexWest,arexWestCuts} from './arex-west.ts'
import {yeongjongSpan,yeongjongBridge} from './yeongjong.ts'
import {namwiryeApproach} from './namwirye.ts'
import {rigidOcs,tunnelOcs} from './rigid-ocs.ts'
import {jungangViaduct} from './jungang.ts'
import {railAbutment,railBank,railCrosshead,railDecks,railFoot,railPierSite,railViaduct,suburbanBank} from './rail-ground.ts'
import {hanyangSide} from './hanyang-yard.ts'
import {gwanggyoHoops} from './stations/gwanggyo.ts'
import {yeojuSide,yeojuYard} from './stations/yeoju-yard.ts'
import {gyeongwonCuts,gyeongwonRiver,gyeongwonShoulder} from './gyeongwon-river.ts'
import {gyeongwonExtra} from './gyeongwon-yard.ts'
import {gwangmyeongLayout} from './gwangmyeong.ts'
import {bufferSite} from './buffer-stop.ts'
import {endOfTrack} from './buffer-stop-model.ts'
import {drawJoins,joinOpenings} from './yard-joins.ts'
import {daebangUnderpass} from './daebang.ts'
import {noryangjinMarket} from './noryangjin-market.ts'
import {yardSupplies} from './yard-supplies.ts'
import {nearRoad,wideSpread,wideYards} from './wide-yards.ts'
import {terminalMarkers} from './terminal-markers.ts'
import {drawMapped,inTrough,mappedAxes,mappedBearer,mappedCuts,mappedEdges,mappedGap,mappedPoints,onMap} from './mapped-roads.ts'
import {tunnelCover} from './tunnel-cover.ts'
import {drawHapjeongHood} from './hapjeong-hood.ts'
import {drawJayangHood,hoodSupport} from './jayang-hood.ts'
import {drawOnyangHood,onyangSupport} from './onyang-hood.ts'
import {drawSindorimHood} from './sindorim-hood.ts'
import {banked,drawSindapBank} from './sindap-bank.ts'

const offset=(x:number)=>()=>x
// Course.tunnel samples every 2 m. At a mesh boundary the short tail of
// an open span can round into the tunnel or vice versa. The track and its
// overhead structures must both use the exact zone split instead.
const undergroundAt=(c:Course,d:number)=>c.line.code.startsWith('K')
  ? (c.track.zones.findLast(([start])=>start<=d)??c.track.zones[0])[1]===1
  : c.tunnel(d)
const metroDeck=(c:Course,d:number)=>/^K[2347]$/.test(c.line.code)&&spans(c).some(s=>s.a<=d&&d<=s.b)
// Section coordinates are relative to the player's road. At a passing
// loop each extra rail tapers onto the adjoining through road. In a
// four-track corridor both pairs remain separate between the stations.
function splitAt(c:Course,d:number){
  if(onMap(c,d))return 0
  const s=c.nearest(d)
  if(!s.siding)return 0
  if(s.stop.code==='211'){
    const w=west(c,s.d,d)
    return w>150||w< -155?0:1
  }
  // The east end of Guil has four independent roads up to Guro's
  // junction. Their projected crossing is on two levels, not a turnout.
  // Keep the pairs separate for both sleeper sizing and switch placement.
  if(c.line.code==='K1'&&s.stop.code==='142')return 1
  if(s.stop.code==='K119'){
    // The toe is on a shallow diagonal, easing to parallel at the heel.
    const side=d<s.d?-1:1
    const t=clamp(side*(turnoutEnd(c,s,side)-d)/(side*c.dir<0?80:62),0,1)
    return t*(1+t-t*t)
  }
  const next=c.stations[s.index+(d>s.d?1:-1)]
  if(s.parallel&&next?.parallel&&next.siding){
    const side=d>s.d?1:-1,length=swapLength(c,s,side)
    return length?smoothstep(0,length,side*(turnoutEnd(c,s,side)-d)):1
  }
  const length=platformReach(c,s,d-s.d)
  return 1-smoothstep(length+24,length+164,Math.abs(d-s.d))
}
const islandWidth=(c:Course,d:number)=>{
  const s=c.nearest(d)
  // Both guideways at Terminal 1 leave the dome through mouths of their own
  // and only close in beyond them (photos 55734 and 55735).
  const length=c.line.code==='Kp'&&s.stop.code==='101'?82:platformReach(c,s,d-s.d)
  // The roads at Gaehwa close up before the scissors 174 m from the stop.
  const taper=c.line.code==='K9'&&s.stop.code==='901'?64:85
  return (clamp(s.width||8,s.stop.code==='K138'?6.2:7.4,11.4)-.92)*(1-smoothstep(length,length+taper,Math.abs(d-s.d)))
}
export function sidingAt(c:Course,d:number){
  if(onMap(c,d))return 0
  const crossover=gaebongAt(c,d)
  if(crossover)return crossover.siding(d)
  const s=c.nearest(d)
  if(s.stop.code==='211'&&s.siding)return (s.siding==='inner'?-1:1)*islandPitch*splitAt(c,d)
  // The Jungnang platform tracks are about 14.5 m apart across the two
  // mains. Their separation contracts again on the Sangbong approach.
  const width=s.stop.code==='K119'?4.95-.8*smoothstep(105,165,(d-s.d)*c.dir):4.15
  const base=width*splitAt(c,d)
  if(s.stop.code==='907'&&c.line.code.startsWith('K9'))return gayangSiding(s,d,base)
  if(c.line.code==='K1'&&s.layout==='twin')return gyeonginSiding(s,d,base)
  if(s.siding==='outer'||s.siding==='middle'||s.siding==='beside')return base+islandWidth(c,d)
  if(s.siding==='behind')return -base-islandWidth(c,d)
  if(s.siding==='inner'){
    const length=platformReach(c,s,d-s.d)
    return -base-8.08*(1-smoothstep(length,length+85,Math.abs(d-s.d)))
  }
  if(s.siding==='through')return base*(nearRoad(c,s)/4.15)
  return -base
}
export function gapAt(c:Course,d:number){
  const mapped=mappedGap(c,d)
  if(mapped!==undefined)return mapped
  const crossover=gaebongAt(c,d)
  if(crossover)return crossover.gap(d)
  const guro=guroLayout(c,d)
  if(guro)return guro.gap
  const han=hanLayout(c,d)
  if(han)return han.gap
  const s=c.nearest(d)
  if(s.layout==='stacked')return spacing(c,d)
  // At Gaehwa the platform roads remain parallel all the way to the
  // buffers beneath the ticket hall. Only the airport end converges.
  if(c.line.code==='K9'&&s.stop.code==='901'&&(d-s.d)*c.dir<0)
    return spacing(c,s.d)+islandWidth(c,s.d)
  if(s.stop.code==='P144-1'){
    const {start,end}=gwangmyeongLayout(s.d,c.dir)
    const depot=smoothstep(start-360,start,d)*(1-smoothstep(end,end+360,d))
    return spacing(c,d)*(1-depot)+61.7*depot
  }
  // Delay the return to open-line spacing until the entire platform
  // clears the train, including the longer approach at Bubal.
  const run=d-s.d,extension=platformReach(c,s,run)-s.half
  const base=spacing(c,extension&&c.line.code==='Kh'?s.d+Math.sign(run)*Math.max(0,Math.abs(run)-extension):d)
  if(s.layout==='twin'&&s.stop.name==='금정'){
    // The inner pair straddles both Gyeongbu through tracks. Add both
    // transfer islands for Line 4. Ease back before the Beomgye portals.
    const pair=13.9+(c.line.code==='K4'?2*(s.width!+2*s.edge):0)
    return pair+(base-pair)*smoothstep(135,460,Math.abs(run))
  }
  if(s.stop.code==='907'&&c.line.code.startsWith('K9'))return gayangGap(s,d,base,sidingAt(c,d))
  // Suwon, Byeongjeom and Dujeong have the Gyeongbu roads between their two islands.
  if(s.siding==='outer'||s.siding==='through')return Math.max(base+2*sidingAt(c,d),wideSpread(c,s,d)??0)
  // One road fewer. The middle road lies halfway, or next to the opposite one.
  if(s.siding==='middle')return base*(1-splitAt(c,d))+2*sidingAt(c,d)
  if(s.siding==='beside')return base+sidingAt(c,d)
  if(c.line.code==='K1'&&s.stop.code==='161')return incheonGap(c,s,d,base)
  // The Seohae Line and its two islands lie between the mains at Neunggok.
  if(s.stop.code==='K321'&&s.siding==='inner'&&/^Kc/.test(c.line.code)){
    const length=platformReach(c,s,run)
    return base+30.75*(1-smoothstep(length,length+280,Math.abs(run)))
  }
  const split=splitSide(c.line.code,s.stop.code)
  if(split)return base+(split.pitch-base)*(1-smoothstep(s.half+extension,s.half+extension+130,Math.abs(run)))
  const gap=s.side<0?base:base+islandWidth(c,d)
  return c.line.code.startsWith('K9')?boreSpacing(c,d,gap):c.line.code==='Kl'?uiSpacing(c,d,gap):gap
}
const outerRoad=(c:Course,d:number)=>gaebongAt(c,d)?.left(d)??Math.min(0,sidingAt(c,d))
const leftEdge=(c:Course,d:number)=>gaebongAt(c,d)?.left(d)??mappedEdges(c,d)?.[0]??Math.min(0,sidingAt(c,d))+Math.min(0,loopWidth(c,d))
const rightEdge=(c:Course,d:number)=>mappedEdges(c,d)?.[1]??gapAt(c,d)-outerRoad(c,d)+Math.max(0,loopWidth(c,d))
/** Offsets of the roads besides the two running ones. The middle road of
 * three splits towards both of them past the platforms. */
export function sideRoads(c:Course,d:number){
  if(onMap(c,d))return mappedAxes(c,d)
  const extra=sidingAt(c,d),kind=c.nearest(d).siding
  return kind==='beside'||kind==='behind'?[extra]:[extra,gapAt(c,d)-extra]
}
/** Where the middle road starts to split, measured from the stop. */
export const forkOf=(c:Course,st:Platform)=>platformReach(c,st,1)+24
export function outerAxis(c:Course,d:number,side:number){
  return side<0?leftEdge(c,d)-hanyangSide(c,d,-1)-yeojuSide(c,d,-1):rightEdge(c,d)+hanyangSide(c,d,1)+yeojuSide(c,d,1)
}
/** Metres from the outermost track to the low fence beside it. */
export const fenceOffset=4
/** A stretch of the fence on one side that a derailed train has run down. */
export type Gap={side:number,a:number,z:number}
const gaps=new WeakMap<Course,Gap[]>()
/** For the sections built from now on. */
export function flatten(c:Course,list:Gap[]){gaps.set(c,list)}
/** What still stands between `a` and `z`. */
function standing(c:Course,side:number,a:number,z:number){
  let out=[[a,z]]
  for(const g of gaps.get(c)??[])if(g.side===side)out=out.flatMap(([p,q])=>g.a>=q||g.z<=p?[[p,q]]:[[p,g.a],[g.z,q]].filter(([u,v])=>v-u>.01))
  return out
}
// Single-track box approaches to the stacked Gimpo Airport interchange.
// Length outside the station is estimated. The opposing service runs on
// the other level, so it must disappear with its track and power rail.
const gimpoReach=360
function gimpoLevel(st:Platform){
  return st.layout==='stacked'&&(st.stop.code==='902'||st.stop.code==='A05')
}
export function isTube(c:Course,d:number){
  if(c.line.code.startsWith('K9')||c.line.code==='Ke'){
    const st=c.nearest(d)
    if(gimpoLevel(st)&&Math.abs(st.d-d)<=gimpoReach)return true
  }
  if(c.line.code.startsWith('K')){
    if(sharedRoute(c,d))return true
    if(splitAt(c,d))return false
    if(c.line.code.startsWith('K9'))return lineNineShield(c,d)
    if(boreForm(c,d)==='ring')return true
    if(c.track.changeAt!==undefined&&Math.abs(d-c.track.changeAt)<430)return true
    if(c.line.code==='Kl')return uiBore(c,d)
    // The Eungam loop is a single bore from the first junction to the last.
    if(c.line.code==='K6'){
      const s=c.before(d)
      return loopStation(s.stop.code)||loopStation(c.stations[s.index+1]?.stop.code??'')
    }
    const n=Number(c.before(d).stop.code)
    return n>=405&&n<=408||n>=554&&n<=558||n>=804&&n<=809
  }
  return ['E','Z','N','F','Y','I'].includes(c.line.code) || (c.line.code!=='G'&&Math.floor(c.before(d).d/1000)%4===2)
}
export function proportions(c:Course){
  if(c.line.code==='Kn')return {roof:4.53,side:2.49,tubeR:2.63,cy:2.07}
  // Ui-Sinseol Line: conductor rail, and a ceiling 3.7 m above the platforms
  // (Hwagye and Bukhansan Ui photographs, read off the screen doors).
  if(c.line.code==='Kl')return {roof:4.5,side:2.94,tubeR:2.85,cy:2.1}
  if(c.line.code.startsWith('K'))return {roof:5.86,side:2.94,tubeR:3.06,cy:2.51}
  const small=c.line.code==='E',older=c.line.code==='G'
  return {roof:small?4.45:older?4.78:5.48,side:small?2.38:2.66,tubeR:small?2.44:2.83,cy:small?1.87:2.2}
}
const interval=(a:number,b:number,step:number,fn:(d:number,i:number)=>void,off=0)=>{
  for(let i=Math.ceil((a-off)/step);i*step+off<b-1e-5;i++)fn(i*step+off,i)
}
function plate(kit:Surfaces,key:string,text:string,dark=false){
  if(!kit.has(key))kit.sign(key,canvasMap(256,128,(ctx,w,h)=>{
    ctx.fillStyle=dark?'#121c25':'#e0dfd3';ctx.fillRect(0,0,w,h)
    ctx.fillStyle=dark?'#fcab33':'#20242b';ctx.textAlign='center';ctx.textBaseline='middle'
    ctx.font='800 88px '+latin;ctx.fillText(text,w/2,h*.53,w*.94)
  }),dark?.87:.57)
  return key
}
// OSM 420058750 leaves the depot-side running road at 333.1 m. The
// simulated opposite road is drawn at the standard spacing, so the two
// approaches need different offsets to reach the same yard point (374.1, 3.1).
export function gimpoLead(dir:number){
  const end=dir>0?374.08044:376.26113,start=end-41
  const width=dir>0?5.62925:6.92234
  const spread=(t:number)=>{
    const u=Math.min(1,Math.max(0,(t-start)/41))
    return u*u*(width*(3-2*u)+41*(dir>0?.214:.207)*(u-1))
  }
  return {start,end,spread}
}

/** The depot road where it leaves the player's own at Gaehwa. */
export function depotLead(c:Course,d:number):number[]{
  const st=c.line.code==='K9'&&c.dir>0?c.nearest(d):undefined
  if(st?.stop.code!=='901')return []
  const {start,end,spread}=gimpoLead(c.dir),t=d-st.d
  return t>=start&&t<=end?[-spread(t)]:[]
}

function depotTurnout(b:Batch,station:number,a:number,z:number,lead:ReturnType<typeof gimpoLead>){
  const c=b.course,dir=c.dir,{start,end,spread}=lead
  const at=(t:number)=>station+dir*t
  const lo=Math.max(a,at(dir>0?start:end)),hi=Math.min(z,at(dir>0?end:start))
  if(hi<=lo)return
  const road=(d:number)=>dir>0?0:gapAt(c,d)
  const axis=(d:number)=>road(d)-dir*spread((d-station)*dir)
  const g=railCentre(c.line.train.gauge)
  b.sweep(ballast(b.kit),lo,hi,[[-2,-.48],[-1.41,-.262],[1.41,-.262],[2,-.48]],0xb2a692,1.7,1,axis)
  for(const q of [-g,g]){
    b.sweep('steel',lo,hi,[[q-.064,-.148],[q-.015,-.11],[q-.015,-.022],[q+.015,-.022],[q+.015,-.11],[q+.064,-.148]],0x835438,1,.72,axis)
    b.sweep('chrome',lo,hi,[[q-.0335,-.022],[q-.032,0],[q+.032,0],[q+.0335,-.022]],0xc9c6bb,1,.72,axis)
  }
  interval(lo,hi,.625,d=>{
    if(Math.abs(axis(d)-road(d))>=2.47)b.box('sleeper',d,axis(d),-.212,2.47,.124,.248,0x938c81)
  })
  // Match the stagger and messenger at the toe, then ease both onto
  // the straight depot wiring at the shared OSM node.
  const wires=(d:number)=>{
    const x=axis(d),p=overhead(c,d,x),t=smoothstep(start,end,(d-station)*dir)
    const q=p.x+(x-p.x)*t
    return [b.coord(d,q,p.y+.013+(4.6-p.y-.013)*t),b.coord(d,q,p.top+(5.58-p.top)*t)]
  }
  let previous=wires(lo)
  for(let i=Math.floor(lo)+1;;i++){
    const d=Math.min(hi,i),next=wires(d)
    for(let j=0;j<2;j++)b.rod('steel',previous[j],next[j],.016,0x594f43,.032)
    if(d>=hi)break
    previous=next
  }
  interval(lo,hi,6,d=>{
    const [low,high]=wires(d)
    b.rod('base',low,high,.014,0x777773)
  })
  const tip=at(start+4)
  if(tip>=lo&&tip<hi){
    const x=road(tip)
    b.box('base',tip,x+dir*1.78,-.11,.63,.24,1.21,0x434548)
    b.box('steel',tip,x+dir*1.78,.028,.65,.059,1.22,0x8e9190)
    for(const j of [-1,1])b.box('steel',tip+j*.22,x+dir*.72,-.11,2.35,.051,.089,0x56575a)
    b.box('steel',at(start+20),x+dir*(g-.154),-.075,.076,.119,4.7,0x63574a)
  }
}

function runningRail(b:Batch,a:number,z:number,x:number,x0:(d:number)=>number,korean:boolean,banked:boolean){
  const web=korean?'rail-web':'grime'
  b.sweep(web,a,z,[[x-.07,-.15,.4],[x-.068,-.132],[x-.012,-.112],[x-.011,-.052],[x-.0335,-.044],[x-.0335,-.013],[x+.0335,-.013],[x+.0335,-.044],[x+.011,-.052],[x+.012,-.112],[x+.071,-.132],[x+.07,-.15,.4]],
    korean?0x724c36:0xa88570,.65,2.2,x0,undefined,banked,undefined,Math.floor(a/65)*65)
  b.sweep('chrome',a,z,[[x-.0335,-.013,.42],[x-.032,-.004],[x-.02,0],[x+.022,0],[x+.033,-.004],[x+.0335,-.013,.42]],korean?0xd7c9b5:0xeceef2,1,2,x0,undefined,banked)
}

export function rails(b:Batch,a:number,z:number,second:boolean,siding=0,axis?:(d:number)=>number){
  const c=b.course,t=c.line.train
  const x0=axis??(siding?(d:number)=>siding===1?sidingAt(c,d):gapAt(c,d)-sidingAt(c,d):second?(d:number)=>gapAt(c,d):offset(0))
  if(t.code==='Kj'||t.code==='Kn')return tyreGuide(b,a,z,x0)
  if(t.code==='Kk')linearMotor(b,a,z,x0)
  if(t.code==='Kp'){
    maglevGuide(b,a,z,x0,second||siding?undefined:(d:number)=>gapAt(c,d))
    return
  }
  const g=railCentre(t.gauge)
  const m=c.nearest((a+z)/2)
  // A road raised over the player's tunnel lies on the surface.
  const ground=b.above||!undergroundAt(c,(a+z)*.5)
  if(slabLine(c)){
    for(const s of [-1,1])runningRail(b,a,z,g*s,x0,true,true)
    return slabTrack(b,a,z,x0,second,g,ground?1:.62)
  }
  const lead=ground&&c.line.code==='K9'&&m.stop.code==='901'&&second===(c.dir<0)?gimpoLead(c.dir):undefined
  if(lead)depotTurnout(b,m.d,a,z,lead)
  const korean=c.line.code.startsWith('K')
  const deck=onHan(c,(a+z)/2)
  const covered=coveredCheongdam(c,(a+z)/2)
  const bridge=ground&&(deck||c.line.code==='T'&&onTruss(c,(a+z)/2))
  const stone=ground&&c.line.code!=='G'&&!bridge&&t.code!=='Kk'
  const width=1.82,slab=!ground&&blockSlab(c)
  const pat=(d:number)=>covered?.44:ground?1:.54+.12*Math.cos(d*.83)**2
  if(bridge){
    // The open deck shows dark steel stringers and a narrow grated walk.
    for(const side of [-1,1]){
      const q=g*side
      b.sweep('paint',a,z,[[q-.17,-.57],[q-.17,-.29],[q+.17,-.29],[q+.17,-.57]],0x633e2e,1,2.4,x0)
      const guard=q-side*.216
      b.sweep('grime',a,z,[[guard-.055,-.149],[guard-.053,-.048],[guard+.045,-.048],[guard+.047,-.149]],0x995a35,.71,2.6,x0)
      b.sweep('steel',a,z,[[guard-.045,-.044],[guard+.037,-.044]],0x886045,1,2.6,x0)
    }
    b.sweep('grime',a,z,[[-.23,-.124],[.23,-.124]],0x9d8171,.91,2.3,x0)
    interval(a,z,1.25,d=>b.box('steel',d,x0(d),-.118,.466,.015,.023,0x4d413c))
  }else if(stone&&korean){
    trackBed(b,a,z,x0,!second,pat((a+z)/2))
  }else if(t.code==='Kk'){
    guidewayDeck(b,a,z,x0,second)
  }else if(slab){
    // The slab lies level between two shallow gutters.
    b.sweep('cement',a,z,[[-width,-.34],[-1.36,-.34],[-1.36,-.2],[1.36,-.2],[1.36,-.34],[width,-.34]],0x8d897f,2.4,2.5,x0,pat)
  }else b.sweep(stone?'stone':'bed',a,z,[[-width,-.32,.2],[-1.34,-.274,.64],[-1,-.264],[-.5,-.29],[0,-.28],[1.1,-.275],[1.5,-.28,.55],[width,-.32,.2]],stone?0xada9a5:0x9d9b99,stone?1.35:2.4,2.5,x0,pat)
  if(!bridge)b.sweep('rubber',a,z,[[-1.77,-.42],[1.77,-.42]],0x252226,1,3,x0)
  for(const s of [-1,1]){
    const x=g*s
    runningRail(b,a,z,x,x0,korean,korean)
    // The textured bed already shades the rail feet and individual pads.
    if(!(stone&&korean))b.sweep('rubber',a,z,[[x-.135,-.194,.25],[x,-.195,.06],[x+.135,-.194,.25]],0x392c22,1,2,x0,undefined,korean)
  }
  if(c.line.code==='E'){
    b.sweep('steel',a,z,[[-.18,-.095],[-.145,-.074],[.145,-.074],[.18,-.095]],0xa9a8a1,1,2,x0)
  }
  // The Goldline and Ui-Sinseol bores carry the rails on plain slabs,
  // without sleepers.
  const poured=!ground&&(goldlineSlab(c)||c.line.code==='Kl')
  if(poured)b.sweep('cement',a,z,[[-1.18,-.34,.6],[-1.14,-.154],[1.14,-.154],[1.18,-.34,.6]],0x8d8b85,3,2.5,x0,pat,true)
  const rng=random(Math.round(a*112))
  interval(a,z,.625,d=>{
    const x=x0(d),roll=b.frame(d).roll*c.layoutSign(d)
    const concrete=korean&&ground&&!bridge
    // Long timbers and bearers continue under both rails in a turnout.
    // Skip the overlapping second sleeper instead of drawing two coplanar faces.
    const single=c.track.sections&&sharedRoute(c,d,122)
    const beside=axis?undefined:mappedBearer(c,d,x)
    const spread=axis?0:beside!==undefined?beside:lead?-c.dir*lead.spread((d-m.d)*c.dir):single?gapAt(c,d):korean&&splitAt(c,d)?sidingAt(c,d)*(second?-1:1):0
    if((single&&second||siding)&&Math.abs(spread)<2.47)return
    if(axis&&onMap(c,d)&&Math.min(Math.abs(x),Math.abs(x-gapAt(c,d)))<2.47)return
    const extra=Math.abs(spread)<2.47?spread:0
    if(concrete&&stone)return lineOneSleeper(b,d,x,extra,g)
    if(t.code==='Kk'&&!extra)return plinth(b,d,x,g,roll,!second)
    if(slab&&!extra){
      for(const side of [-1,1])b.box('cement',d,x+side*g,-.205,.7,.1,.3,0xa39e90,0,0,roll)
      if(second)return
    }else if(!poured)b.box('sleeper',d,x+extra*.5,-.212,(concrete?2.47:2.26)+Math.abs(extra),.124,concrete?.248:.216,tint(bridge?0x553d32:concrete?0x9e9488:ground?0x716862:0x544f4a,.61+rng()*.42),0,0,roll)
    if(second)return
    for(const side of [-1,1]){
      const h=side*g*Math.sin(roll)
      b.box('steel',d,x+side*g,h-.144,.266,.018,.151,0x50382b,0,0,roll)
      for(const clip of [-1,1]){
        b.box('base',d,x+side*g+clip*.092,h-.119,.05,.044,.075,0x594336,0,.14,roll)
        if(concrete)b.box('steel',d,x+side*g+clip*.078,h-.092,.068,.024,.089,0x695141,0,0,roll+clip*.27)
      }
    }
  })
  if(t.wire){
    if(m.stop.code==='P144-1'){
      const hall=gwangmyeongLayout(m.d,c.dir)
      if((a+z)/2>=hall.start&&(a+z)/2<=hall.end)return
    }
    contactRun(b,a,z,x0)
  }else if(t.code==='Kk'){
    // The rail changes over to the walkway side along a side platform.
    const outer=second?1:-1,from=m.d-m.half-5,to=m.d+m.half+5
    const cuts=[a,...[from,to,...depotOpenings(c,a,z,outer).flat()].filter(d=>d>a+.05&&d<z-.05).sort((p,q)=>p-q),z]
    for(let i=1;i<cuts.length;i++){
      const [p,q]=[cuts[i-1],cuts[i]],inside=(p+q)/2>from&&(p+q)/2<to
      if(depotOpenings(c,(p+q)/2,(p+q)/2+.1,outer).length&&(outer<0)!==second)continue
      powerRail(b,p,q,inside&&m.layout==='side'?-outer*1.15:outer*1.5,x0)
    }
  }else{
    const side=goldlineSlab(c)&&!siding?goldlinePower(c,(a+z)/2,!!second):m.side>0?-1:1
    const x=1.15*side
    b.sweep('rubber',a,z,[[x-.085,.064],[x-.087,.177],[x+.085,.177],[x+.085,.064]],0x77654e,1,2,x0)
    b.sweep('steel',a,z,[[x-.055,.085],[x-.055,.117],[x+.055,.117],[x+.055,.085]],0x847661,1,2,x0)
    interval(a,z,2.5,d=>{
      b.box('base',d,x0(d)+x,.006,.115,.29,.09,0x4c3c36)
      b.box('base',d,x0(d)+x,.195,.18,.02,.063,0x423c34)
    })
  }
}
/** Build the overhead conductors of one track, between structure boundaries. */
export function contactRun(b:Batch,a:number,z:number,x0:(d:number)=>number){
  const c=b.course,t=c.line.train,mid=(a+z)/2
  const ground=b.above||!undergroundAt(c,mid),korean=c.line.code.startsWith('K')
  const m=c.nearest(mid)
  if(korean&&rigidOcs(b,a,z,x0,proportions(c).roof))return
  const h=t.wire
  if(ground&&korean){
    if(c.line.code==='K9'&&m.stop.code==='901'){
      const end=m.d-c.dir*85
      a=c.dir>0?Math.max(a,end):a
      z=c.dir<0?Math.min(z,end):z
      if(z<=a)return
    }
    aerial(b,a,z,x0)
    return
  }
  if(korean){
    const dim=proportions(c),nine=c.line.code.startsWith('K9')
    const tube=isTube(c,mid),mountain=!tube&&mountainSection(c,mid)
    const arch=!tube&&sharedArch(c,mid)
    const station=Math.abs(mid-m.d)<platformReach(c,m,mid-m.d)
    // Intersect the hangers with the same box, shield or vault used by
    // seoulTunnel and mountainLining. The station has a higher slab.
    tunnelOcs(b,a,z,x0,dim.roof,(d,x)=>{
      if(station)return dim.roof+.39
      if(tube&&m.layout!=='stacked'){
        const r=nine?3.42:dim.tubeR
        return (nine?2.59:dim.cy)+Math.sqrt(Math.max(0,r*r-(x-x0(d))**2))
      }
      if(!arch&&!mountain)return dim.roof
      const extra=loopWidth(c,d)/2,middle=gapAt(c,d)/2,center=middle+extra
      const half=middle+Math.abs(extra)+(mountain?3.45:dim.side-Math.min(0,sidingAt(c,d)))
      return (mountain?2.12:2.54)+(mountain?5.03:4.05)*Math.sqrt(Math.max(0,1-((x-center)/half)**2))
    })
    return
  }
  b.sweep('steel',a,z,[[-.019,h-.013,.64],[-.012,h+.02],[.012,h+.02],[.019,h-.013,.64]],0x958679,1,2,x0)
  b.sweep('steel',a,z,[[-.035,h+.045],[-.035,h+.13],[.035,h+.13],[.035,h+.045]],0x75756e,1,2,x0)
  const vaulted=!ground&&!isTube(c,(a+z)/2)&&mountainSection(c,(a+z)/2)
  interval(a,z,7.5,d=>{
    const x=x0(d),top=vaulted?6.93:proportions(c).roof
    b.box('steel',d,x,h+.141,.23,.055,.126,0xa8acac)
    if(c.tunnel(d)||Math.abs(d-m.d)<=m.half){
      b.box('steel',d,x,(top+h)/2,.053,top-h-.2,.05,0x515357)
      b.pole('base',d,x,h+.26,.077,.16,0x968c6e)
      b.box('steel',d,x,top-.17,1.75,.087,.08,0x7b7d7c)
    }
  },.23)
}
function tunnel(b:Batch,a:number,z:number,tube:boolean){
  const c=b.course,dim=proportions(c),r=dim.tubeR,cy=dim.cy
  if(!tube&&mountainSection(c,(a+z)/2))return mountainLining(b,a,z,d=>gapAt(c,d))
  if(c.line.code==='Km')return goldlineTunnel(b,a,z)
  if(c.line.code.startsWith('K'))return seoulTunnel(b,a,z,tube)
  const h=dim.roof,wall=tube?r:dim.side
  const other=(d:number)=>rightEdge(c,d),left=(d:number)=>leftEdge(c,d)
  const pow=(d:number,_x:number,y:number)=>{
    return (.26+.74*Math.pow(.5+.5*Math.cos((d-1.25)*PI/7.5),3))*(.48+.4*Math.min(1,y/1.2))*(.89+.11*Math.sin(d*.24))
  }
  // Close the structure under both tracks, including the centre service path
  // where tracks diverge to wrap around island platforms.
  b.sweep('bed',a,z,[[-wall-(tube?.4:13),-.39],[tube?wall+.2:wall+30,-.39]],0x474444,2.6)
  if(tube){
    const profile:ProfilePoint[]=[]
    for(let i=0;i<=28;i++){
      const t=-.34*PI+i/28*PI*1.68
      profile.push([r*Math.cos(t),cy+r*Math.sin(t)])
    }
    b.sweep('liner',a,z,profile,0xadafb5,2.4,1.6,undefined,pow)
    interval(a,z,1.25,(d,j)=>{
      let prev=b.coord(d,r*Math.cos(-.33*PI),cy+r*Math.sin(-.33*PI))
      for(let i=1;i<=16;i++){
        const theta=(-.33+i/16*1.66)*PI
        const next=b.coord(d,r*Math.cos(theta),cy+r*Math.sin(theta))
        b.rod('rubber',prev,next,j%6===0?.04:.017,0x302d2a)
        if(i%2===0&&j%3===0)b.box('steel',d,(r-.04)*Math.cos(theta),cy+(r-.04)*Math.sin(theta),.095,.08,.16,0x625b52)
        prev=next
      }
    })
  }else{
    b.sweep('cement',a,z,[[-wall,-.3,.36],[-wall,.1],[-wall,h-.59],[-wall+.32,h-.25]],0x948884,2.55,1.5,left,pow)
    b.sweep('cement',a,z,[[wall-.32,h-.25],[wall,h-.59],[wall,.1],[wall,-.3,.36]],0x928a85,2.55,1.5,other,pow)
    b.sweep('liner',a,z,[[-wall+.25,h-.22,.57],[1.94,h],[wall+32,h+.55,.56]],0x868178,2.55,2.25,left,pow)
    b.sweep('liner',a,z,[[-2.3,h-.015,.57],[wall-.24,h-.21,.57]],0x766e62,2.55,2.25,other,pow)
    b.sweep('bed',a,z,[[.75,-.355],[wall+1,-.355]],0x575450,3.4)
    interval(a,z,4.4,(d,i)=>{
      const x=other(d)/2
      if(x>1.83&&!splitAt(c,d)){
        b.box('column',d,x,h/2-.27,.28,h+.22,.26,0x494746)
        b.box('base',d,x,h-.39,.56,.26,.42,0x5a5149)
        if(i%4===1)b.box('paint',d,x,.81,.306,.116,.274,0xbaa266)
        b.box('base',d,x,h-.24,other(d)+wall*2,.23,.24,0x443e38)
      }
    })
  }
  const intervalX=(s:number,d:number)=>s*(wall-(tube?.36:.04))+(s===1&&!tube?other(d):left(d))
  for(const side of [-1,1]){
    const shift=(d:number)=>intervalX(side,d)
    const w=.41*side
    b.sweep('cement',a,z,[[-w,-.29,.45],[-w,.06],[w*.95,.06,.2]],0x77736d,1.8,2.6,shift,pow)
    for(let i=0;i<8;i++){
      const y=.43+i*.124+(i>4?.44:0)
      const x=-side*(.15+(i%2)*.035)
      const rr=i===5?.062:.041
      b.sweep(i>4?'steel':'rubber',a,z,[[x-rr,y],[x-rr*.65,y+rr],[x+rr*.63,y+rr],[x+rr,y],[x+rr*.55,y-rr],[x-rr*.64,y-rr],[x-rr,y]],i===7?0x633326:i>4?0x595354:0x26272c,1,3.25,shift)
    }
    interval(a,z,2.5,(d,i)=>{
      const x=shift(d)
      b.box('steel',d,x-side*.055,1.14,.085,1.72,.058,0x5c564c)
      for(const y of [.35,1.41,1.96])b.box('steel',d,x-side*.13,y,.34,.05,.061,0x6d635a)
      if(i%8===4){
        b.box('paint',d,x-side*.201,1.05,.22,.55,.46,0x7a2921)
        b.box('dim',d,x-side*.32,1.22,.03,.06,.31,0xd3c7ad)
      }
    })
  }
  interval(a,z,7.5,(d,i)=>{
    const s=i%2===0?-1:1
    const y=tube?cy+.67:2.85
    const x=intervalX(s,d)-s*.135
    b.box('steel',d,x,y,.143,.21,1.64,0x54544f)
    b.box('lamp',d,x-s*.09,y,.058,.084,1.45,i%9===0?0xffc85c:0xc4e4fe)
    b.box('base',d,x-s*.09,y,.07,.12,.022,0x6d7275)
    if(i%2===0)b.box('dim',d,-1.73,.09,.085,.1,.14,0xffdab1)
  },1.25)
  interval(a,z,50,(d)=>{
    const x=intervalX(-1,d)+.34
    const km=Math.floor(c.chainage(d)/100)
    const key=plate(b.kit,'km'+km,(km/10).toFixed(1))
    b.ownSign(key)
    b.box('paint',d,x,1.83,.38,.22,.045,0x433f39)
    b.face(key,d-.026,x,1.83,.35,.185,0)
  })
  interval(a,z,137.5,d=>{
    const x=1.8
    b.box('rubber',d,x,1.56,.21,.63,.125,0x151719)
    b.box('steel',d,x,.68,.055,1.6,.051,0x635e5d)
    b.box('light',d-.077,x,1.72,.086,.086,.036,new T.Color(.025,2.52,1.16))
    b.box('base',d-.077,x,1.49,.084,.084,.036,0x422d28)
  },42)
}
/** The cement print is dark. This brings it up to clean, dry concrete. */
const paleCement=new T.Color(0xe3dccd).multiplyScalar(2.2)
/** Weathered light grey concrete, above what a hex colour reaches on the brown texture. */
const paleCut=new T.Color(1.12,1.12,1.06)
export function viaduct(b:Batch,a:number,z:number){
  const c=b.course
  if(c.line.code==='Ke'&&arexWest(b,a,z))return
  if(onHan(c,(a+z)/2))return
  if(metroDeck(c,(a+z)/2))return metroViaduct(b,a,z)
  if(c.line.train.code==='Kp')return maglevViaduct(b,a,z)
  if(c.line.train.code==='Kj'){
    for(const side of [-1,1]){
      const x=(d:number)=>side<0?0:gapAt(c,d)
      const edge=side*1.702
      b.sweep('cement',a,z,[[-1.88,-1.58],[-1.88,-.41],[1.88,-.41],[1.88,-1.58]],0x9c978b,1.6,2,x)
      if(onDepotYard(c,(a+z)/2))continue
      // Cab view between Eoryong and Gonje, about 1.3 m above the running
      // beams: a stout parapet with a wide coping, and three rails on
      // cranked posts bolted to its outer face.
      const wall=(u:number,y:number):[number,number]=>[edge+side*u,y]
      b.sweep('cement',a,z,[wall(.06,-.42),wall(.06,.5),wall(0,.5),wall(0,.62),wall(.38,.62),wall(.38,.5),wall(.33,.5),wall(.33,-1.02),wall(.1,-1.02)],0xb3b4b2,1.8,2,x)
      // White cable trough along the foot of the parapet.
      b.sweep('cement',a,z,[wall(-.27,-.41),wall(-.27,-.2),wall(.05,-.2)],0xdcdcd8,1.8,2,x)
      for(const y of [.95,1.15,1.36]){
        const rail=y>1.3?.03:.022
        b.sweep('steel',a,z,[wall(.5-rail,y-rail),wall(.5-rail,y+rail),wall(.5+rail,y+rail),wall(.5+rail,y-rail)],0xb4babb,.85,1.6,x)
      }
      interval(a,z,2,d=>{
        const p=(u:number,y:number)=>b.coord(d,x(d)+edge+side*u,y)
        b.rod('steel',p(.38,.4),p(.5,.86),.02,0xa4abad,.05)
        b.box('steel',d,x(d)+edge+side*.5,1.11,.04,.5,.05,0xa4abad)
      })
    }
    const depot=railDecks(c)[0]
    if(depot){
      if(z<=depot.a||a>=depot.z)return railBank(b,a,z,()=>.66,d=>gapAt(c,d)-.66)
      const d=c.dir===1?depot.z:depot.a
      if(a===d||z===d)railAbutment(b,d,gapAt(c,d)/2,gapAt(c,d)+4.18)
    }
    const centre=(d:number)=>gapAt(c,d)/2
    interval(a-9,z+9,23,s=>{
      if(depot&&(s<depot.a||s>=depot.z))return
      const site=railPierSite(c,s,centre)
      if(!site||site.d<a||site.d>=z)return
      const {d,posts}=site,x=centre(d)
      const left=Math.min(-1.35,x+posts[0]-1.28),right=Math.max(2*x+1.35,x+posts[posts.length-1]+1.28)
      const top=railCrosshead(b,d,(left+right)/2,-1.24,right-left,.82,1.88,0x878378)+.06
      for(const at of posts){
        const foot=Math.min(top-.6,railFoot(c,d,x+at,-16,1.8,1.69))
        b.box('column',d,x+at,(foot+top)/2,1.8,top-foot,1.69,0x969086)
      }
    })
    return
  }
  if(c.line.code==='T'&&onTruss(c,(a+z)/2)){
    const width=gapAt(c,(a+z)/2)
    for(const [x,s] of [[-2.42,-1],[width+2.42,1]]){
      b.sweep('steel',a,z,[[x-.52,-.24],[x-.52,-.14],[x+.52,-.14],[x+.52,-.24]],0x8c8984,1)
      b.sweep('paint',a,z,[[x-.43,-.84],[x-.43,-.44],[x+.43,-.44],[x+.43,-.84]],0x828c90,1)
      for(const y of [.32,.7,.99]){
        b.sweep('steel',a,z,[[x+s*.12,y-.014],[x+s*.12,y+.014],[x+s*.164,y+.014],[x+s*.164,y-.014]],0x83888a,.72)
      }
      interval(a,z,2.5,d=>b.box('steel',d,x+s*.131,.431,.051,1.167,.06,0x979fa2))
      interval(a,z,.89,d=>b.box('rubber',d,x,-.13,1.04,.018,.015,0x474342))
    }
    b.sweep('grime',a,z,[[1.47,-.22],[1.47,-.12],[width-1.47,-.12],[width-1.47,-.22]],0x938777,1.18)
    interval(a,z,2.575,d=>b.box('paint',d,width*.5,-.613,width+5.84,.569,.244,0x778489))
    return
  }
  // From an open portal the rails climb through a concrete cutting before
  // reaching viaduct level. Follow the modelled ground instead of the camera.
  const mid=(a+z)/2
  const riverSpan=c.track.water?.length&&spans(c).some(s=>mid>=s.a&&mid<s.b)
  const yard=c.nearest(mid)
  const ansan=c.line.code==='Kd'&&/^K25[1-8]$/.test(yard.stop.code)
  const suburban=!ansan&&/^K[1c-fhi]/.test(c.line.code)
  const jungang=suburban&&!riverSpan&&jungangViaduct(b,a,z)
  const deck=!riverSpan&&!jungang&&railDecks(c).some(span=>mid>=span.a&&mid<span.z)
  const ilsan=openBankAt(c,mid)
  const openBank=(suburban||ilsan)&&!riverSpan&&!jungang&&!deck
  if(c.line.code==='Kc'&&yard.stop.name==='용산'){
    const at=(mid-yard.d)*c.dir
    if(at>=-965&&at< -185)return
  }
  if(hanLayout(c,mid)||oryuSection(c,mid))return
  // Keep the sloped shoulders, parapets and catenary portals outside the
  // additional Hanyang loops while the running slabs stay on their own axes.
  const left=(d:number)=>outerAxis(c,d,-1)
  const right=(d:number)=>outerAxis(c,d,1)
  if(openBank&&yard.stop.name==='용산'&&Math.abs(mid-yard.d)<490){
    const width=34+Math.max(0,27-Math.abs(mid-yard.d)/10)
    b.sweep(ballast(b.kit),a,z,[[-width,-.72,.33],[-width*.7,-.61,.54],[-4,-.59,.88],[4,-.56,.89],[width*.7,-.61,.51],[width,-.7,.37]],0xc6c0b9,1.48)
    const rng=random(Math.round(mid*52))
    for(const sign of [-1,1]){
      const edge=sign<0?leftEdge:rightEdge
      const shift=(d:number)=>edge(c,d)+sign*3.24
      b.sweep('cement',a,z,[[-.23,-.44],[-.23,-.234],[-.18,-.234],[-.18,-.41],[.18,-.41],[.18,-.234],[.23,-.234],[.23,-.44]],0x898575,.8,2,shift)
      interval(a,z,1.3,d=>{
        if(rng()>.64)return
        grassClump(b,d,shift(d)+sign*(.36+rng()*.57),-.57,.18+rng()*.35,rng)
      })
    }
  }
  const banks=Math.max(1,Math.ceil((z-a)/4)),walls:[from:number,to:number,side:number,ribbed:boolean][]=[]
  // Pale walls on the Gyeonggang Line (y1SC3C0GhiI 1821 s).
  const cast=c.line.code==='Kh'?0xced6db:paleCement
  for(let n=0;n<banks;n++){
    const start=a+n*(z-a)/banks,end=a+(n+1)*(z-a)/banks
    const d=(start+end)*.5,span=end-start+.09,p=c.frame(d)
    const upper=c.surfaceLevel(d)-p.y
    const river=c.track.water?.some(([q,r])=>d>q-10&&d<r+10)
    for(const s of [-1,1]){
      if(joinOpenings(c,d,d+.01,s).length)continue
      const x=s<0?left(d)-2.83:right(d)+2.83
      // The main line comes down to Yeongdeungpo in the open.
      if(upper>-.8&&!(c.line.code.startsWith('K1')&&yard.stop.code==='139')&&!walledCut(c,d)&&!openFields(c,d)&&!stoneCut(c,d)&&!gwangunCover(c,d,s)&&!banked(c,d,s)){
        if(ilsan){
          const last=walls.findLast(w=>w[2]===s),ribbed=upper<ribTop&&ribbedAt(c,d)
          if(last&&last[3]===ribbed&&Math.abs(last[1]-start)<.01)last[1]=end
          else walls.push([start,end,s,ribbed])
        }else{
          // Line 2 cuttings south of Dangsan and Sindorim are plain, pale concrete.
          const plain=c.line.code==='K2'
          b.box('cement',d,x,(upper-.8)*.5,.38,upper+1.6,span,plain?paleCut:cast)
          b.box(plain?'cement':'column',d,x,upper+.45,.46,.78,span,plain?0xb4aea2:0xc3beb2)
          b.box('steel',d,x,upper+.89,.44,.09,span,0x52565a)
          // Smooth pale concrete at Sillim, with a joint between the pours.
          b.box('column',d,x-s*.192,(upper-.8)*.5,.012,upper+1.6,.045,0x8f897d)
        }
      }
      if(!river&&!c.line.code.startsWith('K')){
        b.box('base',d,x+s*12.54,upper-.32,25,.53,span+1.31,0x696c67)
        b.box('base',d,x+s*2.4,upper-.08,4,.12,span+.25,0x777976)
      }
    }
  }
  // The coping follows the slope of the ground instead of stepping with it.
  for(const [u,v,s,ribbed] of walls){
    const shift=(d:number)=>s<0?left(d)-2.83:right(d)+2.83
    const over=(d:number,_:number,h:number)=>h<0?h:h+Math.max(-.79,c.surfaceLevel(d)-c.frame(d).y)
    const strip=(key:'cement'|'steel',half:number,low:number,high:number,color:number|T.Color)=>
      b.sweep(key,u,v,[[-half,low],[-half,high],[half,high],[half,low]],color,2,4,shift,undefined,false,undefined,0,over)
    strip('cement',.19,-1.6,0,cutting.wall)
    if(ribbed){
      // Low parapet at the mouth of the cutting: a pale rib every 1.6 m on a
      // darker wall, with a pipe rail along the top.
      strip('cement',.15,.06,1.2,cutting.recess);strip('cement',.23,1.2,1.32,cutting.cap)
      interval(u,v,1.6,d=>b.box('cement',d,shift(d)-s*.17,over(d,0,.63),.1,1.14,.62,cutting.cap))
      strip('steel',.03,1.58,1.64,0x8c8f8c)
      interval(u,v,3.2,d=>b.box('steel',d,shift(d),over(d,0,1.45),.04,.26,.04,0x8c8f8c))
    }else{strip('cement',.23,.06,.84,cutting.cap);strip('steel',.22,.845,.935,0x52565a)}
  }
  if(c.line.code==='K1'&&yard.layout==='twin'){
    gyeonginBed(b,a,z,d=>leftEdge(c,d),d=>rightEdge(c,d))
  }else{
    b.sweep('cement',a,z,[[-2.72,-1.33],[-2.72,-.35],[-2.6,-.35],[2.52,-.35],[2.52,-1.33]],0xacaaa2,2)
    b.sweep('cement',a,z,[[-2.52,-1.33],[-2.52,-.35],[2.72,-.35],[2.72,-1.33]],0xacaaa2,2,3.2,d=>rightEdge(c,d))
  }
  const northAxes=yongsanNorthAxes(c,mid)
  if(deck)railViaduct(b,a,z,left,right,suburban)
  else if(!riverSpan&&!jungang&&!openBank&&c.line.code.startsWith('K'))
    railBank(b,a,z,left,right)
  if(slabLine(c))centreWalk(b,a,z)
  const flank=(side:number,x0:(d:number)=>number,a:number,z:number)=>{
    const edge=side*2.48
    if(c.line.code==='K9'&&yard.stop.code==='901'&&Math.abs(mid-yard.d)<390){
      // The throat at Gimpo depot shares an at-grade ballast bed with the sidings.
      const x=side*2.4
      b.sweep('stone',a,z,[[x-1.1,-.49],[x+1.1,-.49]],0x918471,1.8,2,x0)
      return
    }
    // Jungang's special deck supplies the slab and piers, not its screens.
    // Draw the wall only (no bank planting), in place of the generic curb.
    if(!openBank&&(!riverSpan||c.line.code.startsWith('Kf'))&&c.line.code.startsWith('K')&&
      (dangsanWall(b,a,z,side,x0)||verge(b,a,z,side,x0,true)))return
    if(openBank){
      if(c.line.code==='Kc'&&gyeongwonShoulder(b,a,z,side,x0))return
      if(suburbanBank(b,a,z,side,x0)||scrub(c,(a+z)/2,side))return
      bankScrub(b,a,z,side,x0)
      const q=side*2.69
      b.sweep('cement',a,z,[[q-.22,-.42],[q-.22,-.19],[q+.22,-.19],[q+.22,-.42]],0xb5afa1,1,2,x0)
      interval(a,z,1.54,d=>b.box('base',d,x0(d)+q,-.18,.44,.025,.021,0x413e36))
      if(!unfencedAt(c,mid)&&!openShoulder(c,mid))for(const [a1,z1] of standing(c,side,a,z).flatMap(([u,v])=>besideNeighbours(c,u,v,d=>x0(d)+side*fenceOffset))){
        interval(a1,z1,3.2,d=>b.box('steel',d,x0(d)+side*fenceOffset,-.52,.07,2.11,.07,0x767971))
        for(const y of [-.44,.03,.48]){
          const x=side*fenceOffset
          b.sweep('steel',a1,z1,[[x,y-.019],[x,y+.019],[x+.032,y+.019]],0x888782,1,2,x0)
        }
      }
      return
    }
    if(slabLine(c))return slabParapet(b,a,z,side,x0)
    if(!riverSpan&&!deck&&grassEdgeAt(c,mid)){
      // A cable trough with loose lids runs along the foot of the ballast.
      const q=side*2.86
      b.sweep('cement',a,z,[[q-.24,-.62],[q-.24,-.4],[q+.24,-.4],[q+.24,-.62]],0xb5b3ab,1,2,x0)
      interval(a,z,1,d=>b.box('base',d,x0(d)+q,-.394,.46,.02,.022,0x5a5850))
      return
    }
    if(c.line.code==='Kk'){
      // EverLine parapets are plain concrete without a rail, almost as high
      // as the front window (RPyeaOIIqRE and Jt-wJk5vgaQ, whole line). The tint takes the brown
      // out of the shared concrete picture.
      const q=side*2.36
      b.sweep('cement',a,z,[[q,-.4,.6],[q,1.14],[q+side*.27,1.14],[q+side*.27,-.4]],0xb6c2cc,2,2.5,x0)
      b.sweep('cement',a,z,[[q-side*.02,1.142],[q+side*.29,1.142]],0xc4d0da,2,2.5,x0)
      interval(a,z,10,d=>b.box('base',d,x0(d)+q-side*.003,.37,.008,1.52,.03,0x8b8577))
      serviceWalk(b,a,z,side,2.63,x0)
      return
    }
    if(c.line.code==='Kh'||c.line.code==='Kd'&&!ansan)return viaductRail(b,a,z,side,x0)
    for(const [u,v] of c.line.code.startsWith('K')&&(!riverSpan||c.line.code.startsWith('Kf'))?bareEdges(c,a,z,side):[[a,z]]){
      if(c.line.code.startsWith('Kf')){
        // Low kerb and steel tubes on every bare deck of the Gyeongchun Line
        // (xd6NO3G6Lh8 906, 1365, 1428, 2145 s).
        b.sweep('cement',u,v,[[edge,-.4,.7],[edge,.1],[edge+side*.3,.1],[edge+side*.3,-.4]],0xc9c7bd,2,2.5,x0)
        const line=edge+side*.16
        for(const y of [.43,.8,1.17])b.sweep('steel',u,v,[[line-.022,y-.02],[line,y+.024],[line+.022,y-.02]],0xb4bcbd,1,3,x0)
        interval(u,v,2,d=>b.box('steel',d,x0(d)+line,.63,.06,1.08,.06,0x9ba4a5))
        continue
      }
      b.sweep('cement',u,v,[[edge,-.4,.7],[edge,.83],[edge+side*.23,.83],[edge+side*.23,-.4]],0xdadbd7,2,2.5,x0)
      for(const y of [1.02,1.23])b.sweep('steel',u,v,[[edge,y-.03],[edge,y+.03],[edge+.04,y+.03]],0xbec6c6,1,2,x0)
      interval(u,v,2.4,d=>b.box('steel',d,x0(d)+edge,1.02,.05,.5,.05,0x6b7073))
    }
  }
  for(const side of [-1,1]){
    const x0=side===-1?left:right
    if(northAxes?.some(x=>side*(x-x0(mid))>1))continue
    // Leave the edge open where a siding runs in.
    let from=a
    for(const [p,q] of [...joinOpenings(c,a,z,side),...depotOpenings(c,a,z,side)].sort((p,q)=>p[0]-q[0])){
      if(p-from>.05)flank(side,x0,from,p)
      from=Math.max(from,q)
    }
    if(from===a)flank(side,x0,a,z)
    else if(z-from>.05)flank(side,x0,from,z)
  }
  if(c.line.code.startsWith('K')){
    supports(a,z,d=>{
      if(hoodSupport(b,d)||onyangSupport(b,d))return
      const north=yongsanNorthAxes(c,d)
      if(north)return support(b,d,north,Math.min(...north)-2.64,Math.max(...north)+2.64)
      const crossing=gaebongAt(c,d)
      if(crossing)return support(b,d,crossing.roads.map(x=>x(d)),crossing.left(d)-2.41,crossing.right(d)+2.41)
      if(c.line.code==='K9'&&yard.stop.code==='901'&&(d-yard.d)*c.dir < -70)return
      const rails=sharedRoute(c,d)?[0]:[0,gapAt(c,d)]
      if(splitAt(c,d))rails.push(sidingAt(c,d),gapAt(c,d)-sidingAt(c,d))
      rails.push(...mappedAxes(c,d))
      if(c.line.code==='Kc'){
        const extra=gyeongwonExtra(c,d)
        if(extra.length){
          rails.push(...extra)
          return support(b,d,rails,Math.min(...rails)-2.61,Math.max(...rails)+2.61)
        }
      }
      if(c.line.code==='K9'&&yard.stop.code==='901'){
        const t=(d-yard.d)*c.dir,lead=gimpoLead(c.dir)
        if(t<lead.end&&lead.spread(t)>.35){
          rails.push((c.dir>0?0:gapAt(c,d))-c.dir*lead.spread(t))
          return support(b,d,rails,Math.min(...rails)-2.41,Math.max(...rails)+2.41)
        }
      }
      support(b,d,rails,left(d)-2.41,right(d)+2.41)
    })
    return
  }
  interval(a,z,30,d=>{
    if(c.line.code==='T'&&c.track.water?.some(([u,v])=>v-u>400&&Math.abs((u+v)*.5-d)<529))return
    const h=6.5
    for(const x of [leftEdge(c,d)-2.29,rightEdge(c,d)+2.29]){
      b.box('steel',d,x,h*.5,.18,h,.18,0x737778)
      b.box('base',d,x,.45,.33,.92,.33,0x999a91)
    }
    b.box('steel',d,gapAt(c,d)/2,h-.18,rightEdge(c,d)-leftEdge(c,d)+4.86,.31,.21,0x777f83)
    for(const x of [0,rightEdge(c,d)]){
      b.box('rubber',d,x,5.42,.039,1.66,.039,0x474b47)
      b.pole('paint',d,x,5.9,.09,.42,0xada99f)
    }
  },2)
}
// The outside face belongs to a change of zone, not to the similar
// lintels at the ends of underground stations.
function exposedPortal(b:Batch,d:number,out:number,wall:number,left:number,right:number,h:number){
  const span=right-left+2*wall,centre=(left+right)/2
  const face=d+out*.39
  b.box('cement',face,centre,h+.85,span+2.36,1.67,.18,0xc6c4ba)
  b.box('cement',d,centre,h+1.81,span+4.68,.19,1.15,0xd1cfc5)
  b.box('steel',face,centre,h+1.65,span+2.5,.085,.31,0x5a605e)
  const panels=Math.ceil(span/2.6)
  for(let i=0;i<=panels;i++){
    b.box('cement',d+out*.49,left-wall+span*i/panels,h+.83,.032,1.56,.04,0x726f66)
  }
  for(const side of [-1,1]){
    const edge=side<0?left-wall:right+wall
    const x=edge+side*.58
    b.box('cement',face,x,h/2-.2,1.1,h+.44,.39,0xb4b4aa)
    b.box('cement',face,x,.3,1.21,1.56,.59,0x868881)
    const drain=edge+side*.97
    b.pole('steel',d+out*.69,drain,h/2+.81,.084,h+1.58,0x949b99)
    for(let y=1.3;y<h+1.5;y+=1.8)b.pole('steel',d+out*.69,drain,y,.113,.072,0x555b58)
    for(let i=0;i<4;i++){
      b.box('paint',d+out*.602,edge+side*.26,1.4+i*.27,.32,.27,.04,i%2?0x383934:0xe5af43)
    }
  }
}
function portal(b:Batch,d:number,narrow:boolean,out=0,under=Infinity){
  const c=b.course,{roof,side,tubeR,cy}=proportions(c)
  const other=gapAt(c,d)
  if(mountainSection(c,d))return mountainPortal(b,d,narrow?0:other,narrow)
  const h=narrow?tubeR+cy-.16:roof-.19
  const wall=narrow?tubeR-.1:side
  // Four roads share one mouth on the Gyeongin line.
  const left=leftEdge(c,d),right=rightEdge(c,d)
  for(const x of [left-wall-.45,right+wall+.45]){
    b.box('cement',d,x,h/2,.96,h+1,.55,0x88827d)
    b.box('rubber',d,x,h*.5,1.04,h-1.3,.57,0x333847)
  }
  if(narrow&&c.line.code.startsWith('K')){
    // The return road enters a bore of its own. Only its dark mouth and the
    // pier between the two are modelled.
    b.box('rubber',d-out*.6,wall+other/2,h/2,other,h+1,.12,0x090b0d)
    if(other-wall>1.9)b.box('cement',d,wall+.12,h/2,.3,h+1,.5,0x7f7a74)
  }else if(narrow)b.box('liner',d,other,h/2,Math.max(.1,other),h+1,.45,0x7a736e)
  const top=Math.min(h+1.74,under)
  b.box('cement',d,(left+right)/2,(h-.04+top)/2,right-left+2*wall+4.5,top-h+.04,.7,0x7a7c78)
  b.box('steel',d,(left+right)/2,h-.11,right-left+2*wall,.15,.18,0x403732)
  if(out&&!narrow&&c.line.code.startsWith('K'))exposedPortal(b,d,out,wall,left,right,h)
  // Hold the ground over a mouth deeper than the front is high, between the
  // retaining walls and with the same coping.
  const upper=c.surfaceLevel(d)-c.frame(d).y,crest=h+1.7
  if(out&&under===Infinity&&c.line.code.startsWith('K')&&upper+.8>crest){
    const l=outerAxis(c,d,-1)-2.83,r=outerAxis(c,d,1)+2.83
    b.box('cement',d,(l+r)/2,(crest+upper+.8)/2,r-l+.38,upper+.8-crest,.38,0x958d82)
    b.box('column',d,(l+r)/2,upper+.45,r-l+.46,.78,.46,0x777675)
    b.box('steel',d,(l+r)/2,upper+.89,r-l+.44,.09,.44,0x52565a)
  }
  for(const side of [-1,1]){
    const x=side<0?-1.82:1.81
    b.box('dim',d-.4,x,.54,.13,.22,.04,0xffbd42)
  }
}
export function trackSection(c:Course,kit:Surfaces,a:number,z:number){
  const b=new Batch(c,kit,'Track '+Math.round(a))
  // Preserve the opposite end's surveyed portals, curvature, overhead
  // supports and bridge decks in the first and last scenery cells.
  if(c.closedCircuit){
    if(a<0)trackSpan(b,c.length+a,c.length+Math.min(z,0))
    if(z>c.length)trackSpan(b,Math.max(0,a-c.length),z-c.length)
    a=Math.max(0,a)
    z=Math.min(c.length,z)
  }
  if(z>a)trackSpan(b,a,z)
  b.finish()
  trimGrass(b)
  return b
}
function trackSpan(b:Batch,a:number,z:number){
  const c=b.course
  // At Incheon each of the three roads has a different end point.
  const turn=incheonStart(c)
  const buffer=turn===undefined?bufferSite(c):undefined
  if(buffer){
    const edge=buffer.face+buffer.dir*2.4
    if(buffer.dir>0)z=Math.min(z,edge)
    else a=Math.max(a,edge)
    if(z<=a)return
    if(buffer.face>=a&&buffer.face<z)endOfTrack(b,buffer,gapAt(c,buffer.face))
  }
  const split:number[]=[a,z]
  const junctions=[seongsuCell(c,a,z),yardCell(c,a,z)]
  for(const junction of junctions)if(junction){
    for(const d of [junction.start,junction.end])if(d>a&&d<z)split.push(d)
    junctionTracks(b,junction,a,z)
  }
  for(const d of [...saetgangCuts(c),...lineNineVaults(c).flatMap(p=>[p.a,p.z]),...cityVaults(c).flat()]){
    if(d>a&&d<z)split.push(d)
    if(d>=a&&d<z&&sharedArch(c,d-.01)!==sharedArch(c,d+.01))saetgangPortal(b,d)
  }
  for(const d of hillBore(c)??[]){
    if(d>a&&d<z)split.push(d)
    // Close the step between the tall vault and the box beside it.
    if(d>=a&&d<z&&c.tunnel(d))for(const tall of [1,1.09])saetgangPortal(b,d,tall)
  }
  for(const d of twinBores(c).flat()){
    if(d>a&&d<z)split.push(d)
    if(d>=a&&d<z)saetgangPortal(b,d)
  }
  // A screen on the EverLine brings its own parapet, so the plain one has to
  // stop exactly where the screen starts.
  if(c.line.code==='Kk')for(const run of barriers(c,a,z))for(const d of [run.first,run.last])if(d>a&&d<z)split.push(d)
  for(const d of boreEnds(c)){
    if(d>a&&d<z)split.push(d)
    if(d>=a&&d<z&&c.tunnel(d)&&sharedArch(c,d-.01)!==sharedArch(c,d+.01))saetgangPortal(b,d)
  }
  for(const d of sillimCuts(c)){
    if(d>a&&d<z)split.push(d)
    if(d>=a&&d<z&&c.tunnel(d))sillimPortal(b,d)
  }
  for(const d of goldlineCuts(c))if(d>=a&&d<z)goldlinePortal(b,d)
  for(const bore of earlyBores(c))for(const d of [bore.a,bore.z]){
    if(d>a&&d<z)split.push(d)
    if(d<a||d>=z)continue
    if(!bore.partition)borePortal(b,d)
    else if(sharedArch(c,d-.01)!==sharedArch(c,d+.01))saetgangPortal(b,d)
  }
  for(const {d,into} of uiMouths(c)){
    if(d>a&&d<z)split.push(d)
    if(d>=a&&d<z)uiMouth(b,d,into)
  }
  uiPoints(b,a,z)
  if(turn!==undefined&&turn>a&&turn<z)split.push(turn)
  const gaebong=getGaebong(c)
  if(gaebong)for(const d of [gaebong.a,gaebong.z])if(d>a&&d<z)split.push(d)
  const fork=guroBounds(c),guil=guilLimits(c)
  for(const d of [...guroLimits(c),...oryuLimits(c)])if(d>a&&d<z)split.push(d)
  for(const zone of [fork,guil])if(zone)for(const d of [zone.a,zone.b])if(d>a&&d<z)split.push(d)
  const ydp=c.line.code.startsWith('K1')&&c.stations.find(s=>s.stop.code==='139')
  if(ydp)for(const d of [ydp.d-475,ydp.d+475])if(d>a&&d<z)split.push(d)
  const sea=yeongjongSpan(c)
  const shuttle=c.line.code==='K1G'?c.stations.find(s=>s.stop.code==='P144-1'):undefined
  const hall=shuttle&&gwangmyeongLayout(shuttle.d,c.dir)
  if(hall)for(const d of [hall.start,hall.end])if(d>a&&d<z)split.push(d)
  for(const d of mappedCuts(c))if(d>a&&d<z)split.push(d)
  if(sea)for(const d of [sea.a,sea.b])if(d>a&&d<z)split.push(d)
  if(c.line.code==='Ke')for(const d of arexWestCuts(c))if(d>a&&d<z)split.push(d)
  for(const d of goldlineSplits(c))if(d>a&&d<z)split.push(d)
  if(c.line.code==='K7')for(const span of spans(c)){
    const d=cheongdamRoofEnd(c,span)
    if(d>a&&d<z)split.push(d)
  }
  for(const section of c.track.sections??[]){
    if(section.single)for(const d of section.single)if(d>a&&d<z)split.push(d)
  }
  if(c.line.code==='Kc'){
    for(const d of gyeongwonCuts(c))if(d>a&&d<z)split.push(d)
    gyeongwonRiver(b,a,z)
    const ys=c.stations.find(st=>st.stop.name==='용산')
    if(ys)for(const d of [ys.d-c.dir*965,ys.d-c.dir*185])if(d>a&&d<z)split.push(d)
  }
  gwangunVerge(b,a,z)
  heungseonWood(b,a,z)
  ulineTowers(b,a,z)
  gyeongchunSpans(b,a,z)
  ulineDepot(b,a,z)
  for(const d of depotEnds(c))if(d>a&&d<z)split.push(d)
  const han=c.track.han
  if(han)for(const d of [han.north,han.south,han.yongsan-c.dir*1100,han.yongsan-c.dir*650,han.yongsan-c.dir*260,han.yongsan-c.dir*180,han.noryangjin+c.dir*460])if(d>a&&d<z)split.push(d)
  const transitions:{d:number,out:number}[]=[]
  if(c.line.code==='T'||c.line.code.startsWith('K'))for(const span of spans(c))if(span.truss||c.line.code!=='T')for(const d of [span.a,span.b])if(d>a&&d<z)split.push(d)
  for(const span of railDecks(c))for(const d of [span.a,span.z])if(d>a&&d<z)split.push(d)
  for(const st of c.stations){
    if(gimpoLevel(st))for(const d of [st.d-gimpoReach,st.d+gimpoReach]){
      if(d>a&&d<z)split.push(d)
    }
    const left=platformEnd(c,st,-1),right=platformEnd(c,st,1)
    // Keep the retaining wall out of the depot turnout even if a streamed
    // section straddles the end of the shared ballast bed.
    if(c.line.code==='K9'&&st.stop.code==='901'){
      const d=st.d+c.dir*390
      if(d>a&&d<z)split.push(d)
    }
    if(st.siding)for(const d of [turnoutEnd(c,st,-1),turnoutEnd(c,st,1)])if(d>a&&d<z)split.push(d)
    if(st.siding==='middle')for(const q of [-1,1]){
      const d=st.d+q*(forkOf(c,st)+11)
      if(d>a&&d<z)split.push(d)
    }
    if(left>=z||right<=a)continue
    for(const d of [left,right])if(d>a&&d<z)split.push(d)
  }
  for(let i=1;i<c.track.zones.length;i++){
    const d=c.track.zones[i][0]
    if(d>=a&&d<z&&c.track.zones[i-1][1]!==c.track.zones[i][1]){
      if(d>a)split.push(d)
      transitions.push({d,out:c.track.zones[i][1]?-1:1})
    }
  }
  split.sort((x,y)=>x-y)
  if(boreEnds(c).length)for(const d of new Set(split))if(d>=a&&d<z){
    const before=boreForm(c,d-.01)==='ring'&&isTube(c,d-.01),after=boreForm(c,d+.01)==='ring'&&isTube(c,d+.01)
    const {side,tubeR,cy}=proportions(c)
    if(before!==after)ringWall(b,d,before?1:-1,gapAt(c,d),side,tubeR,cy)
  }
  for(let j=0;j<split.length-1;j++){
    const start=split[j],end=split[j+1],mid=(start+end)/2
    // Keep short nonzero spans where a cell cut nearly coincides with a
    // portal or platform. Batch.sweep drops only sub-0.1 mm pieces.
    if(end-start<=.0001)continue
    if(junctions.some(j=>j&&(mid-j.start)*j.sign>0&&((mid-j.end)*j.sign<0||'links' in j&&j.branch)))continue
    const st=c.nearest(mid),inPlatform=!st.absent&&Math.abs(st.d-mid)<platformReach(c,st,mid-st.d)
    // The surveyed tunnel zone begins about 13 m beyond the platform.
    // The short throat is already under the campus, not an open viaduct.
    const covered=c.closedCircuit&&st.stop.code==='209'&&(mid-st.d)*c.dir<0
    const underground=covered||undergroundAt(c,mid)
    const tube=isTube(c,mid)
    if(gaebong&&mid>=gaebong.a&&mid<=gaebong.z){
      for(const axis of gaebong.roads)rails(b,start,end,Math.abs(axis(mid))>2.47,0,axis)
      gaebongJunction(b,start,end,gaebong,runningRail)
      viaduct(b,start,end)
      continue
    }
    if(turn!==undefined&&(mid-turn)*c.dir>=0){incheonTrack(b,start,end,rails);continue}
    rails(b,start,end,false)
    if(fork)guroViaducts(b,start,end,fork)
    if(guil&&mid>=guil.a&&mid<=guil.b){guilTrack(b,start,end,guil);continue}
    if(fork&&mid>=fork.a&&mid<=fork.b){guroJunction(b,start,end,fork);continue}
    if(guroYard(b,start,end,inPlatform))continue
    if(ydp&&Math.abs(mid-ydp.d)<475){
      yeongdeungpoYard(b,ydp,start,end)
      if(Number(ydp.platform)<5)rails(b,start,end,true)
      continue
    }
    if(hall&&mid>=hall.start&&mid<=hall.end){
      rails(b,start,end,true)
      continue
    }
    if(han)parallelTracks(b,start,end,inPlatform)
    drawMapped(b,start,end)
    if(st.layout==='island'&&!st.siding&&!underground&&!inPlatform&&/^K[cf]/.test(c.line.code))loopFill(b,start,end)
    if(splitAt(c,mid)){
      if(!underground&&!inPlatform&&!(c.line.code==='K1'&&st.layout==='twin'))b.sweep('cement',start,end,[[-2.42,-1.33],[-2.42,-.36],[2.42,-.36],[2.42,-1.33]],0xacaaa2,2,3,d=>sidingAt(c,d))
      if(!underground&&!inPlatform&&!(c.line.code==='K1'&&st.layout==='twin'))b.sweep('cement',start,end,[[-2.42,-1.33],[-2.42,-.36],[2.42,-.36],[2.42,-1.33]],0xacaaa2,2,3,d=>gapAt(c,d)-sidingAt(c,d))
      if(!underground&&!inPlatform&&/^K[cf]/.test(c.line.code))loopFill(b,start,end)
      rails(b,start,end,true,1)
      if(st.siding==='middle'?Math.abs(mid-st.d)>forkOf(c,st)+11:st.siding!=='beside'&&st.siding!=='behind')rails(b,start,end,true,2)
    }
    if(!sharedRoute(c,mid)&&(!underground||!tube||inPlatform||boreAt(c,mid))&&!(inPlatform&&st.layout==='stacked'))rails(b,start,end,true)
    for(const road of neighbourRoads(c,start,end))rails(b,road.a,road.z,true,0,road.axis)
    if(inPlatform&&!underground&&/^K[12]/.test(c.line.code)&&!metroDeck(c,mid)&&
      railDecks(c).some(span=>mid>=span.a&&mid<span.z)){
      railViaduct(b,start,end,d=>leftEdge(c,d),d=>rightEdge(c,d),false,st)
    }else if(!inPlatform){
      if(underground){
        tunnel(b,start,end,tube)
        if(!tube&&slabLine(c)&&inTwinBore(c,mid))centreWalk(b,start,end,.62)
        if(!covered&&c.line.code.startsWith('K')&&!mountainSection(c,mid))
          tunnelCover(b,start,end,tube,d=>leftEdge(c,d),d=>rightEdge(c,d))
      }
      else if(c.line.code==='K8'&&st.stop.code==='821')namwiryeApproach(b,start,end,st)
      else if(sea&&mid>=sea.a&&mid<=sea.b)yeongjongBridge(b,start,end,sea)
      else if(!inTrough(c,mid)){
        viaduct(b,start,end)
        drawJoins(b,start,end)
      }
    }
  }
  for(const {d,out} of transitions){
    if(c.closedCircuit&&c.nearest(d).stop.code==='209')continue
    portal(b,d,isTube(c,d),out)
  }
  drawHapjeongHood(b,a,z)
  drawJayangHood(b,a,z)
  drawOnyangHood(b,a,z)
  drawSindorimHood(b,a,z)
  drawSindapBank(b,a,z)
  switches(b,a,z,d=>gapAt(c,d),d=>sidingAt(c,d))
  drawOpenLinks(b,a,z)
  mappedPoints(b,a,z)
  wayside(b,a,z)
  terminalMarkers(b,a,z)
  oryuYard(b,a,z)
  if(c.line.code.startsWith('K1'))wideYards(b,a,z)
  line1Lineside(b,a,z)
  yeojuYard(b,a,z)
  gwanggyoHoops(b,a,z)
  stayTowers(b,a,z)
  orangeArch(b,a,z)
  darkCut(b,a,z)
  flatHeadwall(b,a,z)
  hillLift(b,a,z)
  gonjiamWorks(b,a,z)
  roadBox(b,a,z)
  yongsanFlyover(b,a,z)
  yongsanNorthYard(b,a,z)
  if(c.track.han){
    yardSupplies(b,a,z)
    noryangjinMarket(b,a,z)
    daebangUnderpass(b,a,z)
  }
}
/** `under` is the floor of a hall that runs on over the end of the platform. */
export function gateOfTunnel(b:Batch,d:number,under?:number){
  if(b.course.tunnel(d))portal(b,d,isTube(b.course,d),0,under)
}

// Beyond the platform ends the loops close on the mains over one level bed,
// as do the two roads on either side of a single island.
// Daeseong-ri shows ballast with a strip of grass down the middle.
function loopFill(b:Batch,a:number,z:number){
  const c=b.course,island=!c.nearest((a+z)/2).siding,roads=(d:number)=>{
    const gap=gapAt(c,d),loop=sidingAt(c,d)
    return island?[0,gap]:[0,loop,gap-loop,gap].sort((p,q)=>p-q)
  }
  for(let i=0;i<(island?1:3);i++){
    const half=(d:number)=>Math.max(.01,(roads(d)[i+1]-roads(d)[i])/2-2.38)
    const centre=(d:number)=>(roads(d)[i+1]+roads(d)[i])/2
    const w=Math.max(half(a),half(z))
    if(w<.2)continue
    const lay=(share:number,y:number,color:number)=>b.sweep(ballast(b.kit),a,z,[[-w*share,y],[w*share,y]],color,1.48,3,centre,undefined,false,d=>half(d)/w)
    lay(1,-.42,0xc2bbb0)
    if(w>1.6)lay(.46,-.4,0x9a9a62)
  }
}

// All six Han River tracks use the same chainage, so decks, signals,
// contact wires and the ballast transitions meet at both abutments.
function parallelTracks(b:Batch,a:number,z:number,station:boolean){
  const c=b.course,mid=(a+z)/2
  const layout=hanLayout(c,mid)
  if(!layout)return
  const deck=onHan(c,mid)
  const memo=new Map<number,number[]>()
  const roads=(d:number)=>{
    let p=memo.get(d)
    if(!p){
      const section=hanLayout(c,d)??layout
      p=[...section.positions,...hanSiding(c,d)]
      memo.set(d,p)
    }
    return p
  }
  if(!deck){
    const edges=(d:number)=>roads(d)
    const lo=(d:number)=>Math.min(...edges(d)),hi=(d:number)=>Math.max(...edges(d))
    // Sloped shoulders and shared fill under the fan of tracks.
    b.sweep(ballast(b.kit),a,z,[[-11,-14,.32],[-4,-.72,.59],[-2,-.46],[0,-.46]],0x9c937c,2.2,2,lo)
    b.sweep(ballast(b.kit),a,z,[[0,-.46],[2,-.46],[4,-.72,.59],[11,-14,.32]],0x9c937c,2.2,2,hi)
    const parts=Math.ceil((z-a)/3)
    const grass=smoothstep(185,486,Math.abs(layout.y))*smoothstep(154,218,Math.abs(mid-c.track.han!.noryangjin))
    const fill=new T.Color(0xd2ccc6).lerp(new T.Color(0xb4ae94),grass)
    const seed=random(Math.floor(a*137))
    for(let i=0;i<parts;i++){
      const start=a+i*(z-a)/parts,end=a+(i+1)*(z-a)/parts,d=(start+end)/2
      const left=lo(d)-2.7,right=hi(d)+2.7
      const profile:ProfilePoint[]=[[left,-.52]]
      for(let x=Math.ceil(left);x<right;x+=1.5)profile.push([x,-.52,.88+.09*Math.sin(x*1.79+d*.82)])
      profile.push([right,-.52])
      b.sweep(ballast(b.kit),start,end,profile,fill,1.48,1.48)
      if(grass<.1)continue
      const axes=roads(d)
      for(let x=left;x<right;x+=.8+seed()){
        if(axes.some(u=>Math.abs(x-u)<2.22)||seed()>.48)continue
        const count=1+seed()*1.5
        for(let k=0;k<count;k++){
          const h=(.08+seed()*.35)*grass
          grassClump(b,d+seed()*.63,x+seed()*.59,-.52,h,seed)
        }
      }
    }
  }
  // The upper roads and their overhead fittings are drawn by the
  // flyover model up to the throat of the eastern platform pair.
  const active=(i:number)=>i===layout.pair||i===layout.pair+1
  const lower=(i:number)=>{
    if(layout.y< -260&&layout.y>=-650)return active(i)
    if(layout.y>=-260&&layout.y< -180)return active(i)||Math.floor(i/2)!==(layout.pair===0?4:layout.pair===2?3:0)
    return true
  }
  for(let i=0;i<roads(mid).length;i++){
    if(active(i)||!lower(i))continue
    const axis=(d:number)=>roads(d)[i]
    const anchor=i===14?1:i===15?5:i<6?(i<layout.pair?layout.pair:layout.pair+1):i<10-layout.pair?0:5
    if([a,mid,z].every(d=>Math.abs(axis(d)-roads(d)[anchor])<.026))continue
    if(!deck)trackBed(b,a,z,axis,false,1)
    for(const s of [-1,1]){
      const q=s*.751
      runningRail(b,a,z,q,axis,true,!deck)
      if(deck)b.sweep('steel',a,z,[[q*.65-.036,-.156],[q*.65-.036,-.04],[q*.65+.036,-.04],[q*.65+.036,-.156]],0x735541,1,2,axis)
    }
    if(deck)interval(a,z,.673,d=>b.box('sleeper',d,axis(d),-.21,2.35,.12,.22,0x593f31))
    else interval(a,z,.625,d=>lineOneSleeper(b,d,axis(d),0,.751))
    aerial(b,a,z,axis)
  }
  if(station)return
  if(!deck)hanBanks(b,a,z,roads)
  supports(a,z,d=>{
    // The footbridge spans the tracks here. Keep the wires running below it.
    if(Math.abs((d-c.track.han!.noryangjin)*c.dir+130)<16)return
    const fromHall=Math.abs(d-c.track.han!.yongsan)
    if(fromHall>105&&fromHall<174)return
    const p=yongsanNorthAxes(c,d)??roads(d).filter((_,i)=>lower(i))
    if(deck)hanSupport(b,d,p)
    else support(b,d,p,Math.min(...p)-2.64,Math.max(...p)+2.64)
  })
}

function hanBanks(b:Batch,a:number,z:number,roads:(d:number)=>number[]){
  const c=b.course,h=c.track.han!,dir=c.dir
  const north=(d:number)=>(h.north-d)*dir
  const south=(d:number)=>(d-h.south)*dir
  const west=(d:number)=>dir===1?Math.max(...roads(d)):Math.min(...roads(d))
  const mid=(a+z)/2
  const seed=random(Math.floor(a*73))
  if(north(mid)>184&&north(mid)<534){
    const wall=(d:number)=>west(d)+4.6*dir
    b.sweep('cement',a,z,[[-.12,-.86],[-.12,3.07],[.12,3.07],[.12,-.86]],0xc1b9a3,3,2,wall)
    for(let i=0;i<9;i++){
      const y=.13+.35*i
      b.sweep('paint',a,z,[[-.13,y],[.13,y],[.13,y+.048],[-.13,y+.048]],i===2?0x89524b:0x88857a,1,2,wall)
    }
    interval(a,z,3.7,d=>b.box('steel',d,wall(d),1.39,.33,3.53,.13,0x797c76))
  }
  // The mapped Ichon-ro and Noryangjin-ro 17-gil overpasses, their
  // approaches and their traffic share one deck in seoul-roads.ts.
  const verge=north(mid)>=0&&north(mid)<550||south(mid)>=0&&south(mid)<463
  if(!verge)return
  const duct=offset(-2.24)
  b.sweep('cement',a,z,[[-.19,-.56],[-.19,-.24],[.19,-.24],[.19,-.56]],0xb3ab9b,1.32,2,duct)
  interval(a,z,1.32,d=>b.box('rubber',d,duct(),-.235,.38,.014,.021,0x514d42))
  for(const s of [-1,1]){
    const edge=(d:number)=>s<0?Math.min(...roads(d)):Math.max(...roads(d))
    interval(a,z,1.71,d=>{
      const q=edge(d)+s*2.52
      for(let i=0;i<6;i++){
        const y=.07+seed()*.42
        b.box('base',d+seed(),q+s*seed(),y/2-.61,.072,y,.29,seed()<.65?0x6e7b37:0x7f6933,0,seed()-.5,seed()-.5)
      }
    })
  }
}

// At Cheongdam only daylight and cable trays change at the end of the
// road deck. The same catenary continues over the exposed approach.
function metroViaduct(b:Batch,a:number,z:number){
  const c=b.course,code=c.line.code,mid=(a+z)*.5
  const covered=coveredCheongdam(c,mid),dongjak=code==='K4'
  const jamsil=code==='K2'&&c.frame(mid).x>0
  const gap=gapAt(c,mid)
  const blue=dongjak?0x426f90:0x696d69
  const edge=2.61
  b.sweep('cement',a,z,[[-edge,-1.71],[-edge,-.43],[gap+edge,-.43],[gap+edge,-1.71]],covered?0x676763:0x90887c,2.5)
  for(const side of [-1,1]){
    const track=side<0?0:gap
    const x=track+side*edge
    const walk=x-side*.42
    b.sweep('cement',a,z,[[walk-.41,-.48],[walk-.41,.06],[walk+.41,.06],[walk+.41,-.48]],covered?0x75746d:0xada9a2,1.4)
    interval(a,z,1.6,d=>b.box('rubber',d,walk,.058,.81,.01,.025,0x403d32))
    const acoustic=!jamsil&&dangsanWall(b,a,z,side,()=>track)
    const open=code!=='K2'||acoustic?undefined:!jamsil?dangsanRail:side*c.layoutSign(mid)*c.dir>0?jamsilRail:jamsilPales
    const sidewall=acoustic?.28:open?Math.max(-.2,open.from):code==='K7'?.61:dongjak?.44:.82
    b.sweep('paint',a,z,[[x-.084,-.58],[x-.084,sidewall],[x+.084,sidewall],[x+.084,-.58]],open?.color??blue,1.37)
    if(open)pickets(b,a,z,x,open)
    for(const y of acoustic||open?[]:[sidewall+.1,sidewall+.36]){
      b.sweep('steel',a,z,[[x-.027,y-.022],[x-.027,y+.027],[x+.027,y+.027],[x+.027,y-.022]],0x848c8b,1)
    }
    if(!acoustic&&!open)interval(a,z,2.56,d=>b.box('steel',d,x,sidewall+.18,.067,.44,.065,0x6f7a7b))
    if(covered){
      for(let i=0;i<4;i++){
        const q=x-.15*side,y=.18+i*.089
        b.sweep('rubber',a,z,[[q-.04,y-.03],[q-.04,y+.03],[q+.04,y+.03],[q+.04,y-.03]],0x303534,1)
      }
    }
    for(const rail of [-1,1]){
      const u=track+rail*.498
      b.sweep('grime',a,z,[[u-.045,-.17],[u-.045,-.052],[u+.045,-.052],[u+.045,-.17]],0x714835,.81,2.4)
    }
  }
  supports(a,z,d=>support(b,d,[0,gap],-2.47,gap+2.47))
}
