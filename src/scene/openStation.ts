import {stationKey} from './stations/ansan-line.ts'
import {windowSeat} from './stations/plastic-seats.ts'
import {stripReach,windowStrip} from './stations/line-plaques.ts'
import glazing from '../../native/metal/src/port/data/station-glazing.json' with {type:'json'}
import {darkSlabs} from './stations/dark-slabs.ts'
import {gwanggyoHouse,gwanggyoRib,gwanggyoWalls} from './stations/gwanggyo.ts'
import {geumjeongStation} from './geumjeong.ts'
import {dangsanStation,dangsanDoors} from './dangsan.ts'
import {platformDetails} from './platform-details.ts'
import {doorFinish,finishPitch,orangePads,railwayOpen,unlitByDay} from './platform-finish.ts'
import {glassChart} from './stations/platform-charts.ts'
import {doorHead,doorPanes} from './stations/door-heads.ts'
import {stationSurvey} from './station-survey.ts'
import {jayangStation} from './jayang.ts'
import {indicatorDistance} from './stop-guide.ts'
import {belowConcourse,levelGates,pierce,stairwell,underpassEnd,underpassSteps} from './platform-access.ts'
export {belowConcourse}
import {konkuk,konkukAccess,konkukHall,konkukRoof,konkukSide,konkukDoors} from './konkuk.ts'
import {oksuStation} from './oksu-station.ts'
import {gyeongwonAccess,gyeongwonHall,gyeongwonStation} from './gyeongwon-station.ts'
import {gyeongwonExtra} from './gyeongwon-yard.ts'
import {tree} from './seoul-facades.ts'
import {Batch,HALF,PI,random,tint,type ProfilePoint} from './geometry.ts'
import type {signs} from './signs.ts'
import {support,supports,suspension,aerial} from './catenary.ts'
import type {Course,Platform} from '../course.ts'
import {hanLayout,hanSiding} from './han.ts'
import {idleFill,middlePair} from './stations/idle-edge.ts'
import {gapAt,sidingAt} from './way.ts'
import {gaehwa} from './gaehwa.ts'
import {hanyangPlatform} from './hanyang-platform.ts'
import {hanyangSeoul} from './hanyang-seoul.ts'
import {hanyangOuter,hanyangSide} from './hanyang-yard.ts'
import {yeojuSide} from './stations/yeoju-yard.ts'
import {railFoot} from './rail-ground.ts'
import {yongsanRoof} from './yongsan-roof.ts'
import {guilStation} from './guil.ts'
import {buildGuro} from './guro-station.ts'
import {sindorimStation} from './sindorim.ts'
import {hasCrossing,stationCrossing} from './stations/crossings.ts'
import {yeongdeungpoStation} from './yeongdeungpo.ts'
import {gyeonginForm} from './stations/gyeongin-halls.ts'
import {gyeonginStation} from './stations/gyeongin.ts'
import {underStation} from './stations/under-station.ts'
import {namwiryeStation} from './namwirye.ts'
import {airportStation} from './airport-stations.ts'
import {arexStation,arexSurface} from './stations/arex.ts'
import {maglevStation,maglevSteps,maglevStop} from './stations/maglev.ts'
import {yangchonStation} from './stations/yangchon.ts'
import {gwangmyeongStation} from './gwangmyeong.ts'
import {jangamStation} from './dobong.ts'
import {sinnaeStation} from './stations/sinnae.ts'
import {rearFence} from './stations/rear-fences.ts'
import {footbridge,groundGate,groundHouse,terminalGate,terminalRoom} from './stations/ground-houses.ts'
import {dobongsanChord,dobongsanInset,dobongsanStation} from './stations/dobongsan.ts'
import {gyeonggangStation,hallHeight,samdongArm,vaultLength} from './gyeonggang.ts'
import {platformAccess,platformEnd} from './turnout.ts'
import {incheon1,incheon1Station} from './stations/incheon1.ts'
import {incheon2,incheon2Station} from './stations/incheon2.ts'
import {stationFront} from './stations/station-front.ts'
import {screened,wellScreen} from './stations/well-screen.ts'
import {archArms,arched,archRoof,buildLineShed,butterfly,butterflyRoof,latticed,latticeRoof,lineShed,shedHeight,shedUnderDeck,shedInset,valley,vaulted,vaultRoof,steelRoom,waitingBooth} from './stations/line-sheds.ts'
import {platformLift,platformLifts,postStripes,wallLocker,wallLockers} from './stations/line34-props.ts'
import {everline,everlineStation} from './stations/everline.ts'
import {elevated,finish,lineTwoLook,repeats,stairAxis} from './stations/line2-finish.ts'
import {campusPlatforms} from './stations/line2-campus.ts'
import {lineTwoElevated} from './stations/line2-elevated.ts'
import {seohae,seohaeStation} from './stations/seohae.ts'
import {gullRoof,gullRoomAt,gullCanopy} from './stations/gyeonggang-canopy.ts'
import {sindun,sindunHall,sindunRoof} from './stations/sindun.ts'
import {suinRoof,suinStation,type SuinRoof} from './stations/suin.ts'
import {deckHall,deckSoffit,deckStation} from './stations/deck-hall.ts'
import {suinHall,suinHalls,suinSlab} from './stations/suin-hall.ts'
import {stationHouses} from './stations/houses.ts'
import {viaductHouse,viaductStorey} from './stations/viaduct-house.ts'
import {buildMetroStorey,metroStorey} from './stations/metro-storey.ts'
import {sinchonCeiling,sinchonHall,sinchonStation} from './stations/sinchon.ts'
import {canopies,canopyWires,nameStrip,pairOf,stationRoof,vendors,waitingRoom,lift,tubePost} from './stations/canopies.ts'
import {undercroft} from './stations/undercroft.ts'
import {cheonmasanBrace,cheonmasanCeiling,cheonmasanWall,windowBays} from './stations/cheonmasan.ts'
import {refugeWall} from './stations/refuge-walls.ts'
import {escalatorPair,escalators} from './stations/escalators.ts'
import {cheongnyangni,cheongnyangniFloor,cheongnyangniHall,hallDeck} from './stations/cheongnyangni.ts'
import {neighbourRoads,bridgeSpan,neighbours} from './stations/neighbour.ts'
import {hallGable,hallLook,hallVault,hallWings,type HallLook} from './stations/over-halls.ts'
import {hallHoles,stationHall,type Hall} from './concourse.ts'
import {deckReach,deckShell,planDeckHall,planIslandHall,planUnderHall,underDeckHall} from './stations/bridge-hall.ts'
import {pungsan,stoneWalls} from './stations/pungsan.ts'
import {sangbong,sangbongFence,sangbongJungang,sangbongIsland,sangbongWells} from './stations/sangbong.ts'
import {planULineHall} from './stations/uline-hall.ts'
import {uLineBoard,uLineEave,uLineHall,uLineLift,uLineRoof} from './stations/uline.ts'
import {glassMarks,screenFrame,screenHead,screenLook} from './stations/incheon-screens.ts'
import {hannamHanger,hannamInset,hannamShed,hannamStation} from './stations/hannam.ts'

import {hangGuide} from './stations/direction-boards.ts'
type Signs=ReturnType<typeof signs>
export type Apron={left:number,right:number,fence:number}

// Both edges of an island between a main and a refuge track serve one
// direction. The strip there is chosen by the island, not by the edge.
function refugeHeader(c:Course,st:Platform,labels:Signs,edge:number,s:number){
  const far=(edge>gapAt(c,st.d)/2)!==st.side>0
  return s===st.side===far?labels.refugeHeaders![+far]:far?labels.farHeader:labels.header
}

/** Advertising frame on the platform side of the fixed panes. Many of them
 * stand empty and only show the white back light. */
function adFrame(b:Batch,d:number,x:number,s:number,f:number,w:number,print:string|undefined,empty:boolean){
  const h=1.62,y=f+1.33
  b.box('steel',d,x+s*.075,y,.13,h+.1,w+.1,0xaeb3b3)
  b.box('strip',d,x+s*.143,y,.008,h,w,empty||!print?0xe3e8e8:0xf3f5f4)
  if(print&&!empty)b.face(print,d,x+s*.149,y,Math.min(w,h)-.04,h-.04,s*HALF)
}

// KORAIL gates have nearly floor-to-ceiling glazing in black gaskets.
// The fixed lights sit on the track side of the moving door pockets.
// KORAIL doors of the Ilsan, Gwacheon and Ansan lines carry the line colour,
// seen at 316, 438, 451 and 455, where Line 1 has the operator's navy.
const korailTrim:Readonly<Record<string,number>>={K3:0xe28c45,K4:0x4faacf}
export function stationDoors(b:Batch,labels:Signs,positions:number[],edge:number,s:number,f:number,
  width:number,line:number,a:number,z:number,leaves?:[Batch,Batch]){
  const x=edge+s*.18,top=f+2.27
  const kh=b.course.line.code==='Kh',kk=b.course.line.code==='Kk'
  const st=b.course.nearest((a+z)/2)
  const look=lineTwoLook(b.course,st),shed=look&&!look.bare
  if(konkuk(b.course,st)||look?.gates)return konkukDoors(b,positions,x,s,f,width,a,z,labels.warning,leaves)
  const namwirye=b.course.line.code==='K8'&&st.stop.code==='821'
  // At a four-track station the two faces of each island serve the
  // same direction. Read the sign for the physical road behind the glass.
  const paired=!!labels.nineLocalHeader
  // The refuge track behind platform 2 at Sangbong runs the same way.
  const other=paired?edge>gapAt(b.course,st.d)/2:sangbongJungang(b.course.line.code,st.stop.code)?edge>0:s!==st.side
  const rapid=paired&&s===(other?1:-1)
  const band=rapid?labels.nineExpressBand:labels.nineLocalBand
  const header=paired?other?
    (rapid?labels.nineFarExpressHeader:labels.nineFarLocalHeader):
    (rapid?labels.nineExpressHeader:labels.nineLocalHeader):
    labels.refugeHeaders?refugeHeader(b.course,st,labels,edge,s):other?labels.farHeader:labels.header
  // The return train at Yeoju faces the opposite end of the island.
  if(kh&&other&&st.stop.code==='K420')positions=positions.toReversed().map(d=>a+z-d)
  const dobong=b.course.line.code==='K7'&&st.stop.code==='710'
  // Line 1 surface platforms have no painted lines beside the doors. From
  // Gaebong to Incheon a dull red band crosses the glass (#4413, #4329,
  // #4821, #4820, #277); Songnae has none (#30890).
  const line1=b.course.line.code.startsWith('K1')&&!!labels.korail
  const red=line1&&/^1(4[3-9]|5[1-9]|6[01])$/.test(st.stop.code)
  const dangsan=b.course.line.code==='K2'&&st.stop.code==='237'
  const jayang=b.course.line.code==='K7'&&st.stop.code==='728'
  const hongdae=b.course.line.code==='Kc'&&/^K31[1-5]$/.test(st.stop.code)
  // The back of Yongsan platform 3 is Gyeongui–Jungang platform 2.
  // Keep the mint stripe and omit the Line 1 next-station strip here.
  const transfer=st.stop.name==='용산'&&b.course.track.han&&s===b.course.dir&&
    Math.abs(edge-hanLayout(b.course,st.d)!.positions[0]+s*(12-st.edge))<.01
  // Cheongna and Yeongjong have charcoal door heads without the blue line.
  const charcoal=b.course.line.code==='Ke'&&['A071','A072'].includes(st.stop.code)
  // Below ground the airport railway has bare steel heads, dark mullions
  // and a row of red marks. Cargo Terminal and Terminal 1 show a blue line.
  const airport=b.course.line.code==='Ke'&&!st.outside
  // Line 9 marks the emergency panes in red and leaves the sliding doors
  // plain, with three round notices low on the glass.
  const nine=b.course.line.code.startsWith('K9')&&st.stop.code!=='901'
  // Ribbed pale lintels with a sky-blue name strip, on the airport maglev.
  const maglev=b.course.line.code==='Kp'
  // White enamel frames, dark green glass and one golden line.
  const gold=b.course.line.code==='Km'
  const id=st.stop.code
  // Shinbundang: white frames, near-black glass and one dark notice band.
  // GTX-A: the same white head with orchid jambs and an orchid stripe.
  const shin=b.course.line.code==='Kg',gtx=b.course.line.code.startsWith('Ko')
  // Mint door heads: Seobinggo and Hannam 2019, Eungbong 2019 and 2022.
  const jungang=/^KcS?$/.test(b.course.line.code)&&(['K110','K111','K112','K113','K115','K116','K117'].includes(st.stop.code)||/^K(1(1[89]|2\d|3[0-8])|3(1[789]|2\d|3[0-5]))$/.test(st.stop.code))||
    b.course.line.code==='Ki'&&/^S(0[789]|10)$/.test(st.stop.code)||
    b.course.line.code.startsWith('Kf')&&/^(P1[234]|K1(1[89]|2))/.test(st.stop.code)
  // These doors divide the glass at waist height (#358, #462, #932, #7997).
  // Hoegi (#3172) and Gyeongchun Sangbong (#954) have undivided panes, and
  // Yongsan, Wangsimni, Jungnang and Sangbong show no clear photograph.
  const split=jungang&&/^K[cf]/.test(b.course.line.code)&&!/^K(110|116|118|119|120)$/.test(st.stop.code)
  const divide=(k:Batch,d:number,x:number,l:number)=>{
    k.box('rubber',d,x,f+1.04,.04,.17,l,0x1d2226)
    k.box('steel',d,x,f+1.04,.062,.062,l,metal)
  }
  const headerTrim=gtx?0xb36fae:shin?0xd3d5d4:gold?0xd9a035:maglev?0xb3b9be:transfer||jungang?0x76bdae:b.course.line.code==='Ki'&&st.outside&&id==='S11'?0x45bfa0:b.course.line.code==='Ki'&&(!st.outside||id==='S12')?0xa2d532:hongdae?0x43a5a1:b.course.line.code==='Ke'&&st.stop.code==='A06'?0x5cb6dc:charcoal?0x54575c:
    // Incheon Line 1 has no blue line at the stations of 2009 and 2025.
    b.course.line.code==='Ka'&&id>'I132'?0x8f8886:b.course.line.code==='Ka'&&id<'I110'?0xb9bdc0:
    airport?['A09','A10','A11'].includes(st.stop.code)?0x3f8fc4:0x9b9fa3:
    st.stop.code==='K245'?0xe6a62d:st.stop.code==='443'?0x52abc8:st.stop.code==='141'?0x1a317b:undefined
  // The Suin section has an orange stripe. Choji keeps the blue of Line 4.
  const bundang=(b.course.line.code==='Kd'||b.course.line.code==='Kh')&&!st.outside
  const amber=bundang&&!kh||b.course.line.code==='Kd'&&/^K(209|210|233|24[89]|250|259|26[0-79]|270)$/.test(st.stop.code)
  const trim=gtx||shin?headerTrim!:dangsan?0x328247:look?.bare?0x74787b:amber?0xeda22c:b.course.line.code==='Kd'&&st.stop.code==='K254'?0x52abc8:jayang?0x717d27:st.stop.code==='K114'?0x4a977e:dobong?0x576923:namwirye?0xe4e2dc:kh?0x3f74bd:labels.warning?0x777a78:headerTrim??(labels.korail?korailTrim[b.course.line.code]??0x175099:nine?0xb9bec1:line)
  // Korail stops on Lines 1, 3 and 4 keep the operator's own doors.
  // Line 9: a plain mid-grey head with the names printed on it, bare posts and
  // slate blue frames round the glass (#5130, #5033, #5128, #5122, #39227).
  const maker=labels.korail&&!hongdae?undefined:nine?{head:0x71767b,frame:0x9b9fa3,glass:0x95abb0,rim:0x46565f,plain:true}:
    // Gimpo Goldline: a white head over one broad golden line, and a lime bar
    // across the fixed panes (#6716, #6366, #30567, #30585).
    gold?{head:0xf4f4f1,frame:0xeff0ee,glass:0x3f6f63,bar:0xb4bd3c}:
    airport?{head:0x8b9095,frame:0x9b9fa3,glass:0x95abb0,plain:true}:doorFinish(b.course.line.code,st.stop.code)
  const strip=labels.korail?undefined:doorHead(b.course.line.code,st.stop.code)
  const panes=labels.korail?undefined:doorPanes(b.course.line.code,st.stop.code)
  // Incheon Lines 1 and 2 and the Seohae Line print strips on clear panes.
  const printed=screenLook(b.course.line.code,st),prints=printed&&glassMarks(b,printed,st,st.d,x,s,f)
  const metal=printed?screenFrame[printed][0]:gtx?0xdcdad5:shin?0xe6e8e7:gold?0xeff0ee:maglev?0xb3b9be:charcoal?0x74777d:dangsan||shed?0x414344:look?0x74787b:jayang?0xe8eae8:st.stop.code==='K114'?0xc1e1d8:dobong?0xd9dad6:namwirye?0xe6e2d9:kh?0xd6d6d0:kk?0xdfe2df:labels.warning?0x48494b:labels.korail&&!maker?0xc6c8c8:maker?.frame??(b.course.line.code==='Ka'?0xe2e5e7:0x9b9fa3)
  // Photo series in docs/seoul-station-survey.md. The orange reveal
  // surrounds each opening, while the broad band travels with each leaf.
  const orange=b.course.line.code==='Kb'
  const uline=b.course.line.code.startsWith('Kj')&&id>='U110'&&id<='U125'
  // Only Hoeryong still had its red runners in the recent platform photographs.
  // Balgok and Beomgol lay dark mats at some of the doors.
  const mat=uline?({U110:3,U111:1,U112:2} as Record<string,number>)[id]??0:0
  // Dongdaemun, 2018 to 2026 photographs: purple posts beside each doorway.
  const purple=b.course.line.code==='K4'&&id==='421'
  // Dongmyo (#27896) has lilac strips beside its doors.
  const lilac=!!maker&&b.course.line.code.startsWith('K1')&&id==='127'
  const jamb=lilac?0x7560ab:purple?0x7a66ad:orange?0xeb923a:gtx?0xb36fae:uline?0xe6e6e2:metal
  const whiteHead=kk||gtx||shin||orange||gold||uline||jayang||dangsan||shed
  const xx=x-s*.12
  b.sweep('base',a,z,[[xx,top,.57],[xx,top+.65],[x+s*.12,top+.65],[x+s*.12,top],[xx,top,.57]],whiteHead?0xf3f4f3:bundang?0xe2e5e6:maker?.head??metal)
  // A separate plate keeps the lit face of the lintel flat.
  const flush=!!maker&&(labels.flushHeader||nine||gold||airport)
  if(flush)b.sweep('base',a,z,[[x+s*.1225,top,1.25],[x+s*.1225,top+.65,1.25]],maker.head)
  const pale=printed&&screenHead[printed]
  if(pale)b.sweep('base',a,z,[[x+s*.1225,top,1.35],[x+s*.1225,top+.65,1.55]],pale)
  for(const v of [-1,1]){
    const print=flush&&v===s,q=x+v*(print?.128:.124)
    if(print){
      // Lines 5 to 8 run the line colour above the names.
      const h=/^K[5-8]/.test(b.course.line.code)?.5:.068
      if(strip?.stripe!==false)b.sweep('paint',a,z,[[q,top+h],[q,top+h+(gold?.052:.031)]],trim)
      b.sweep('base',a,z,[[q,top+.56],[q,top+.566]],0x9a9ea2)
      continue
    }
    if(orange)b.sweep('paint',a,z,[[q,top],[q,top+.064]],jamb)
    else if(!strip&&!maker?.plain)b.sweep('paint',a,z,maker?.strip?[[q,top+.004],[q,top+maker.strip]]:[[q,top+.068],[q,top+(gtx?.16:gold?.125:.099)]],trim)
    // As bright as the printed name strips, so that both read as one band.
    if(strip?.band!==undefined)b.sweep('strip',a,z,[[x+v*.1225,top+.13,.647],[x+v*.1225,top+.53,.647]],strip.band)
    if(strip?.stripe)b.sweep('paint',a,z,[[q,top+.488],[q,top+.516]],trim)
    // Names on the Gyeongui-Jungang and Gyeongchun heads stand below both seams.
    for(const h of /^K[cf]/.test(b.course.line.code)&&!maker?[.51,.57]:[.32,.55])b.sweep('base',a,z,[[q,top+h],[q,top+h+.009]],0x787e85)
  }
  b.sweep('steel',a,z,[[x-.128,top+.645],[x-.128,top+.678],[x+.128,top+.678],[x+.128,top+.645]],0x646970)
  const display=labels.indicator&&s===st.side&&Math.abs(edge-s*st.edge)<.01?
    indicatorDistance(b.course,st):undefined
  let bays=0
  const fixed=(lo:number,hi:number,recess=false)=>{
    if(!recess&&display!==undefined&&lo<display-1.55&&hi>display+.39){
      fixed(lo,display-1.55)
      fixed(display-1.55,display+.39,true)
      fixed(display+.39,hi)
      return
    }
    const count=recess?1:Math.ceil((hi-lo)/1.68)
    for(let j=0;j<count;j++){
      const l=(hi-lo)/count,d=lo+(j+.5)*l
      if(l<.15)continue
      const pane=x-s*.045
      // EverLine lights sit in broad white frames with a black border.
      if(kk)for(const o of [-1,1])b.box('base',d+o*(l/2-.05),pane,f+1.13,.11,2.26,.1,metal)
      else b.box(gold?'base':'steel',d-l/2+.04,pane,f+1.13,.125,2.26,.08,airport?0x45494d:metal)
      b.box('base',d,pane,f+(kk?.13:.094),.092,kk?.26:.188,l,kk?metal:printed?screenFrame[printed][1]:0x93989c)
      if(recess){
        // Service cutout around the angled cab display. Keep the mullion
        // clear of its face and the full-height passenger leaves intact.
        b.box('glass',d,pane,f+.8675,.024,1.345,l-.08,0x95abb0)
        b.box('glass',d-.377,pane,f+1.878,.024,.676,l-.834,0x95abb0)
        b.box('steel',hi-.415,pane+s*.36,f+1.879,.044,.676,.754,0x424749)
        for(const h of [1.54,2.206])b.box('steel',hi-.415,pane+s*.18,f+h,.398,.041,.754,metal)
        b.box('steel',hi-.046,pane+s*.18,f+1.879,.398,.676,.016,metal)
      }else b.box('glass',d,pane,f+1.205,.024,2.02,l-.08,printed?0x6a7577:gold?0x3f6f63:gtx||shin||bundang?0x66747a:maker?.glass??0x95abb0)
      for(const h of [f+(kk?.295:.201),top-.044])b.box('rubber',d,pane,h,.063,kk?.07:.046,l-.08,panes?.rim??0x222528)
      for(const dir of [-1,1])b.box('rubber',d+dir*(l*.5-(kk?.135:.055)),pane,f+(kk?1.24:1.196),.061,kk?1.87:1.955,kk?.07:.032,panes?.rim??0x222628)
      if(prints){
        if(!recess)prints.pane(d,pane,l-.08,j,count,Math.round(lo/5)%2===0)
        continue
      }
      if(split){
        divide(b,d,pane,l-.08)
        // Emergency panes carry a red push bar under the rail.
        if(j===0&&l>.7)b.box('paint',d,pane,f+.9,.05,.075,l-.14,0xa8383a)
        continue
      }
      if(!panes||panes.every||j===0)b.box('paint',d,pane,f+1.02,.031,kh?.041:kk?.115:nine?.068:red?.085:.041,l-(kk?.33:.11),kh&&!bundang?0xc03526:kk?0xb23238:airport||nine?0xb5463e:gtx?0x8e2f42:shin?0xb3282f:bundang?0xa9adb0:red?0x9c4543:uline?0xa93a34:maker?.bar??0x9ebec3)
      // A network map in every fourth bay: photos 26551, 30195 and 5925, and 30575 on the Goldline.
      if(labels.networkMap&&j===0&&l>1.2&&++bays%4===2){
        b.face(labels.networkMap,d,pane+s*.022,f+1.62,1.2,.9,s*HALF)
      }else if(labels.poem&&j===0&&l>1&&bays%4===0){
        b.face(labels.poem,d,pane+s*.022,f+1.6,.8,1.2,s*HALF)
      }else if(labels.cityGlass&&l>.95&&j===0){
        for(const k of [-1,1])b.face(labels.cityGlass.name,d,pane+k*.023,f+1.5,.77,.294,k*HALF)
      }else if(band&&l>.8){
        b.face(band,d,pane+s*.022,f+1.09,.77,.154,s*HALF)
      }else if(kh&&!bundang){
        for(const h of [1.14,1.179,1.218])b.box('paint',d,pane,f+h,.033,.016,l-.11,0xd4d8d2)
      }else if(kk){
        // Emergency wording along the red band, too small to read.
        if(l>.9)b.box('paint',d,pane,f+1.02,.034,.018,.52,0xeccfce)
      }else if(!panes&&j===0&&l>.7)b.face(labels.operator,d,pane+s*.021,f+1.31,.407,.11,s*HALF)
    }
  }
  let cursor=a
  positions.forEach((d,i)=>{
    fixed(cursor,d-width*.5)
    if(panes?.ads&&i%2&&d-width*.5-cursor>1.9&&(display===undefined||Math.abs((cursor+d-width*.5)/2-display)>2.6))adFrame(b,(cursor+d-width*.5)/2,x+s*.02,s,f,Math.min(2.3,d-width*.5-cursor-.3),labels.ads[(i>>1)%4],i%8===7)
    // One sheet to a car, on the pane beside its third door.
    else if(panes&&labels.charts&&i%4===2&&d-width*.5-cursor>1.2&&(display===undefined||Math.abs(cursor+.84-display)>1.9))
      glassChart(b,labels.charts,cursor+Math.min(.84,(d-width*.5-cursor)/Math.ceil((d-width*.5-cursor)/1.68)/2),x-s*.045,s,f,1.16)
    if(labels.gateAd&&i%6===3&&d-width*.5-cursor>1.9&&(display===undefined||Math.abs((cursor+d-width*.5)/2-display)>2.6)){
      // A notice as high as the doors under a lit box: photos 30243 and 30218.
      const q=(cursor+d-width*.5)/2,w=Math.min(2.6,d-width*.5-cursor-.2)
      b.box('steel',q,x+s*.03,f+1.17,.05,2.06,w+.06,0x9da3a6)
      b.face(labels.gateAd[0],q,x+s*.058,f+1.17,w,2,s*HALF)
      b.box('steel',q,x+s*.2,top+.33,.16,.52,w+.04,0xb7bbbc)
      b.face(labels.gateAd[1],q,x+s*.283,top+.33,w,.48,s*HALF)
    }
    cursor=d+width*.5
    for(const o of [-1,1]){
      const leaf=leaves?.[o<0?0:1]??b
      const mid=d+o*width*.25,px=x+s*.058,span=width*.5-.01
      leaf.box('glass',mid,px,f+1.203,.028,2.04,span,printed?0x6a7577:gold?0x3f6f63:gtx||shin||bundang?0x66747a:maker?.glass??0x99b9c3)
      if(kk){
        leaf.box('base',mid,px,f+.1,.058,.2,span,metal)
        for(const e of [.032,width*.5-.032])leaf.box('base',d+o*e,px,f+1.16,.056,2.12,.062,metal)
      }else leaf.box('steel',mid,px,f+.068,.058,.136,span,metal)
      if(gold)leaf.box('paint',mid,px,f+.24,.044,.13,span-.16,0xe6c22a)
      for(const h of [f+(kk?.235:.156),top-.064])leaf.box('rubber',mid,px,h,.046,.082,span,maker?.rim??0x202226)
      leaf.box('rubber',d+o*(panes?.02:kk?.092:.034),px,f+1.16,.049,2.08,panes?.036:.064,panes?.rim??0x1d2226)
      leaf.box('rubber',d+o*(width*.5-(kk?.09:.032)),px,f+1.16,.049,2.08,.059,maker?.rim??0x1d2226)
      if(prints)prints.leaf(leaf,mid,px,span-.11,o)
      else if(orange){
        leaf.box('paint',mid,px,f+1.08,.039,.137,span-.106,0xe58c35)
      }else if(labels.cityGlass){
        leaf.box('paint',mid,px,f+1.036,.033,.074,span-.106,0x343539)
        for(const k of [-1,1]){
          leaf.face(labels.cityGlass.name,mid,px+k*.023,f+1.5,.57,.218,k*HALF)
          leaf.face(labels.cityGlass.gap,mid,px+k*.023,f+.694,.73,.431,k*HALF)
        }
      }else if(labels.warning){
        leaf.box('paint',mid,px,f+1.036,.033,.036,span-.106,0x9c5148)
        for(const k of [-1,1])leaf.face(labels.warning,mid,px+k*.024,f+1.38,.691,.207,k*HALF)
        if(b.course.line.code!=='K6')b.box('paint',mid,edge+s*.421,f+.016,.174,.014,.79,0xe5ac38)
        if(b.course.line.code!=='K6')for(const k of [-1,1])b.box('paint',mid+k*.187,edge+s*.571,f+.022,.069,.012,.48,0xe5ac38,s*k*.69)
      }else if(shin||gtx){
        // Notice band with the door number, level with the hand.
        leaf.box('paint',mid,px,f+1.16,.034,.1,span-.12,shin?0x17191c:0xbfc0c4)
        if(gtx)leaf.box('paint',mid,px,f+.3,.034,.16,span-.13,0xe3b81c)
        leaf.box('paint',d+o*.2,px,f+1.16,.038,.05,.05,shin?0xdadcdc:0x7a2f63)
      }else if(maker?.rim&&labels.caution&&!(nine&&id<='925')){
        // A dark strip at waist height and a rounded notice above it.
        if(!panes)leaf.box('paint',mid,px,f+1.1,.033,.085,span-.106,0x3c4f57)
        leaf.face(labels.caution,mid,px+s*.018,f+1.38,.62,.155,s*HALF)
        // Lines 5 and 6 repeat it at the foot of the glass.
        if(panes)leaf.face(labels.caution,mid,px+s*.018,f+.31,.62,.155,s*HALF)
      }else if(split){
        // A black strip with the door number over the rail, a yellow warning at the foot.
        divide(leaf,mid,px,span-.09)
        leaf.box('rubber',mid,px,f+1.16,.034,.1,span-.106,0x24272b)
        leaf.box('paint',mid,px,f+.27,.036,.13,span-.13,0xe9b51f)
      }else if(nine){
        for(const k of [-1,0,1])leaf.box('paint',mid+k*.085,px,f+.92,.034,.058,.058,0xdfe2e3)
        if(labels.caution)leaf.face(labels.caution,mid,px+s*.018,f+1.38,.62,.155,s*HALF)
      }else{
        leaf.box('paint',mid,px,f+1.036,.033,kk?.09:red?.085:.058,span-.106,kh&&!bundang?0xc03526:kk?0x4d5253:airport?0xb5463e:bundang?0xb13a3c:red?0x9c4543:uline?0xa93a34:maker?.bar??0xbfe1c8)
        // Dark band with the gap warning at the foot, on the airport railway
        // (#39347, #36893, #36555, #40372, #6411).
        if(b.course.line.code==='Ke'&&labels.caution){
          leaf.box('paint',mid,px,f+.27,.034,.15,span-.106,0x3a3f42)
          leaf.face(labels.caution,mid,px+s*.019,f+.27,.56,.14,s*HALF)
        }
        // Yellow gap warning along the foot of each EverLine leaf.
        if(kk)leaf.box('paint',mid,px,f+.35,.034,.15,span-.24,0xe9c51f)
        // EverLine prints the door number on the grey band itself.
        if(kk)leaf.box('paint',d+o*.24,px,f+1.036,.037,.034,.1,0xdfe3e2)
        else{
          leaf.box('paint',d+o*.128,px,f+1.36,.04,.143,.098,0xf0f0f0)
          leaf.box('paint',d+o*.128,px,f+1.344,.042,.051,.076,0x2760a1)
        }
      }
      b.box('base',d+o*(width*.5+.023),x,f+1.137,.235,2.274,.111,jamb)
      // No coloured ticks beside the pads on the Gyeongui, Gyeongchun and Ui lines.
      if(!panes&&!shin&&!gtx&&!gold&&!nine&&!airport&&!line1&&!bundang&&!orangePads(b.course.line.code,id)&&!/^K[cfl]/.test(b.course.line.code))b.box('paint',d+o*(width*.5+.19),edge+s*1.28,f+.017,.61,.01,.066,trim)
      b.box('base',d+o*width*.5,x,top+.33,.25,.657,.014,0x777f82)
    }
    // Separate red runners on the photographed U Line platform faces.
    // Leave gaps at the fixed panels and keep the mats on the slab.
    if(mat&&i%mat===0){
      const length=Math.min(width+1.46,2*(d-a),2*(z-d))
      if(length>0)b.box('base',d,edge+s*.819,f+.016,1.022,.032,length,mat===1?0x91393a:0x45484b)
    }
    b.box('rubber',d,x,top+.662,.241,.067,.44,0x313638)
    for(let j=-1;j<=1;j++)b.box('light',d+j*.141,x,top+.675,.248,.029,.126,j===0?0xd48b39:0x539778)
    // Name strips belong on the passenger side of the door head. Keep
    // the rail side clear for the maintenance covers and pilot lights.
    if(uline&&i%4===1&&labels.headMap)b.face(labels.headMap,d,x+s*.132,top+.35,3.4,.5,s*HALF)
    if(!transfer&&header&&(headerTrim!==undefined||i%2===0))b.face(header,d,x+s*(flush?.134:.132),top+.33,2.22,.37,s*HALF)
    // A pair of screens set into the head of the later phases, one door in
    // four: photos 33257, 31168, 33792 and 33773. The spacing is estimated.
    const screen=other?labels.nineFarScreen:labels.nineScreen
    if(nine&&screen&&i%4===1)b.face(screen,d,x+s*.134,top+.335,1.5,.375,s*HALF)
    if(nine)b.box('light',d,x+s*.129,top+.115,.014,.024,.34,0xf2f3f0)
  })
  fixed(cursor,z)
  if(dangsan)dangsanDoors(b,st,labels,positions,edge,s,f,width)
}

// docs/seoul-station-survey.md links the platform views. Only model the
// outside edge of a plain side platform. Dimensions are estimates in metres:
// sill, head, frame spacing, frame paint and the visible division of the panes.
const uLineWall=(route:string,id:string)=>route.startsWith('Kj')&&id>='U110'&&id<='U125'
const sideWindows:Record<string,(number|string)[]>=glazing
// Columns clad in bronze panels stand out from the wall at Guri, with raking
// struts across the windows (24465, 33210, 46949). Yangjeong has plain brown
// ones (33521, 23135). Widths are estimates.
const wallPiers:Readonly<Record<string,{wide:number,deep:number,color:number,trim?:number,brace?:number}>>={
  K123:{wide:.95,deep:.5,color:0xa08c7a,trim:0xd6cdbf,brace:0xbdb08f},
  K125:{wide:.3,deep:.42,color:0x7d706d},
  // Obin: pale panelled ones between tall windows (33546, 34978).
  K134:{wide:.62,deep:.36,color:0xcfd2d1,trim:0x9a9e9d},
  // Jungnang: square cream ones in the window line (33960).
  K119:{wide:.44,deep:.24,color:0xd3ccba}
}
// Grey granite below the windows at Sinnae (7053, 26755) and Byeollae (6011, 31043).
const sillStone:Readonly<Record<string,number>>={P122:0xb3afa8,P124:0xaaa7a1}
export function windowWall(b:Batch,st:Platform,x:number,s:number,a:number,z:number,f:number,roof:number,panel=0xd4d7d5,name?:string){
  if(st.layout!=='side'||st.side!==-1)return false
  const route=b.course.line.code,id=st.stop.code
  let row=sideWindows[route.slice(0,2)+'/'+id]
  if(st.siding){
    // On this section the two through roads run between the local tracks.
    // Jungnang carries its roof on both walls. Elsewhere use the observed
    // Seoul-bound wall only.
    if(st.siding!=='through')return false
    if((route==='Kc'||route.startsWith('Kf'))&&id==='K119')row=[1.22,3.72,1.7,'#c5c6c0','slide']
    else if(route==='Kc'&&(id==='K123'||id==='K125')){
      // Both walls carry windows. Keep the row from the table.
    }else if(s!==b.course.dir)return false
    else if((route==='K1S'||route==='K1D')&&id==='P151')row=[1.82,2.9,1.37,'#706766','aqua']
    else if(route==='K1S'&&id==='P159')row=[1.11,2.62,1.27,'#d3d4ce','slider']
    else return false
  }
  if(uLineWall(route,id))row=[.69,2.84,1.49,'#949da2','uline']
  if(!row)return false
  const [low,high,pitch,paint,style]=row as [number,number,number,string,string]
  const frame=parseInt(paint.slice(1),16)
  const sill=f+low,head=f+high,q=x-s*.064
  const rail=(height:number,depth:number,proud=0,color=frame)=>{
    b.sweep('paint',a,z,[[q-s*proud,height-depth/2],[q-s*proud,height+depth/2],[x+s*.024,height+depth/2]],color)
  }
  // Gulbongsan: white panels under the yellow window band.
  // Set the skin proud of the slab. Coplanar faces flicker from outside.
  const o=x+s*.045
  const stone=route.startsWith('Kf')?sillStone[id]:undefined
  const tiled=style==='square'||stone!==undefined,pitch0=finishPitch['wall-square']
  b.sweep(tiled?'wall-square':'base',a,z,[[o,-1.42],[o,sill],[q,sill],[q,f]],route.startsWith('Kf')&&id==='P135'?0xdfe1e2:style==='uline'?0x5d6771:stone??panel,tiled?pitch0:1,3.2,undefined,undefined,false,undefined,tiled?Math.round(st.d/pitch0)*pitch0:0)
  // Ssangyong (#33430, #537): green translucent panes, open above.
  const screen=route.startsWith('K1')&&id==='P171'
  b.sweep('glass',a,z,[[x,sill],[x,head]],screen?0x63b59c:style==='aqua'?0x7ac4cc:0xb8d0dc)
  if(screen)b.sweep('base',a,z,[[x+s*.03,head],[x+s*.03,sill]],0x7fbfa8)
  if(style!=='truss'&&!screen)b.sweep('base',a,z,[[x,head],[x,roof],[q,roof],[q,head]],style==='uline'?0x8b8078:panel)
  for(const y of [sill,head])rail(y,.078)
  if(style==='slider'){
    for(const y of [f+1.28,f+1.86])rail(y,.063)
  }else if(style==='slide'){
    // Jungnang (2881, 33960): sliding panes over two courses of cream panels,
    // tall fixed panes above them. Read against the 2.5 m name board.
    rail(f+2.1,.075)
    rail(f+.64,.016,.004,0x55554f)
  }else if(style!=='strip'&&style!=='truss'&&style!=='louver')rail((sill+head)/2,.042)
  if(style==='tile')rail(f+low/2,.017)
  if(style==='uline'){
    rail(f+1.17,.068)
    for(let i=0;i<5;i++){
      const d=a+(z-a)*(i+.5)/5,v=x+s*.14
      for(const k of [-1,1])b.rod('paint',b.coord(d,v,sill-.04),b.coord(d+k*2.03,v,roof-.13),.128,0x267c9e)
    }
  }
  if(style==='louver')for(let y=head+.11;y<roof-.04;y+=.127)rail(y,.044,.012)
  // Taupe slats over the glass, photographs 44713 and 43862. They stand far
  // enough off the backing for the shadow lines to hold at a distance.
  if(style==='uline')for(let y=head+.14;y<roof-.06;y+=.17)rail(y,.085,.05,0x9a8f86)
  const n=Math.ceil((z-a)/pitch),step=(z-a)/n
  const clad=route==='Kc'||id==='K119'?wallPiers[id]:undefined
  for(let i=0;i<=n;i++){
    const d=a+i*step,post=i%4===0
    if(style==='slide'&&i<n){
      b.box('paint',d+step/2,x-s*.05,f+1.66,.07,.88,.045,frame)
      b.box('paint',d,q-s*.004,f+.61,.012,1.18,.016,0x55554f)
    }
    if(clad&&post){
      const {wide,deep,color,trim,brace}=clad,v=x-s*deep/2
      b.box('base',d,v,(f+roof)/2,deep,roof-f,wide,color)
      b.box('base',d,v,f+.06,deep+.02,.12,wide+.02,0x3a3633)
      if(trim!==undefined)for(const y of [.95,2.15,3.35])b.box('steel',d,v,f+y,deep+.008,.018,wide+.008,trim)
      if(name&&i%8===4)nameStrip(b,name,d,x-s*deep,f+1.95,.03,-s)
      if(brace!==undefined&&i<n)for(const [m,k] of [[d+wide/2,d+2*step],[Math.min(z,d+4*step)-wide/2,d+2*step]])
        b.rod('paint',b.coord(m,x-s*.2,f+.35),b.coord(k,x-s*.2,roof-.1),.09,brace)
      continue
    }
    const bottom=post||style==='strip'||style==='tile'?f:sill
    const top=post||style==='strip'||style==='truss'?roof:head
    b.box('paint',d,x-s*.033,(top+bottom)/2,post?.146:.094,top-bottom,post?.106:.054,frame)
    // Every other post has the blue name strip (#33476, #33960, #33521).
    if(name&&!clad&&i%8===4)nameStrip(b,name,d,x-s*.033,f+1.95,.08,-s)
    if(i===n)continue
    if(style==='slider')b.box('steel',d+step*.5,x-s*.046,f+1.57,.083,.58,.055,0x656f74)
    if(style==='truss'||style==='brace'){
      const brace=style==='brace',y=brace?f+.08:head,v=x-s*(brace?.17:.074)
      b.rod('paint',b.coord(d,v,i%2?roof:y),b.coord(d+step,v,i%2?y:roof),brace?.105:.04,frame,brace?0:.073)
    }
  }
  return true
}

type Bench=(d:number,x:number,s:number)=>void
// Platforms under a concourse slab have a finished ceiling instead.
const coveredStops=new Set(['청량리','왕십리','백마','덕소','도농','죽전'])
export function openStation(b:Batch,st:Platform,aprons:Apron[],labels:Signs,f:number,gap:number,bench:Bench){
  if(st.stop.name==='금정'&&st.layout==='twin'&&aprons.length===2)return geumjeongStation(b,st,aprons,labels,f,gap,bench)
  if(b.course.line.code==='K2'&&st.stop.code==='237'&&aprons.length===2){
    dangsanStation(b,st,aprons,labels,f,gap)
    catenary(b,st,aprons[0].left,aprons[1].right,false,true)
    return
  }
  if(elevated(b.course,st)&&aprons.length===2){
    planUnderHall(b.course,st,aprons,f,platformAccess(b.course,st),aprons.map(p=>stairAxis(p.left,p.right,p.fence)))
    lineTwoElevated(b,st,aprons,labels,f,gap)
    catenary(b,st,aprons[0].left,aprons[1].right,false,true)
    return
  }
  if(b.course.line.code==='K7'&&st.stop.code==='728')return jayangStation(b,st,labels,f,gap)
  if(everline(b.course,st))return everlineStation(b,st,aprons,labels,f,gap,stairs)
  if(st.stop.name==='옥수')return oksuStation(b,st,aprons,labels,f,gap,bench)
  if(b.course.line.code==='K1'&&st.stop.code==='142')return guilStation(b,st,labels,f)
  if(b.course.line.code.startsWith('K1')&&st.stop.code==='141')return buildGuro(b,st,aprons,labels,f,bench)
  if(b.course.line.code.startsWith('K1')&&st.stop.code==='140')return sindorimStation(b,st,aprons,labels,f,gap,bench)
  if(b.course.line.code.startsWith('K1')&&st.stop.code==='139')return yeongdeungpoStation(b,st,aprons,labels,f,gap,bench)
  if(gyeonginForm(b.course,st))return gyeonginStation(b,st,aprons,labels,f)
  const gyeonggang=b.course.line.code==='Kh'
  const a=platformEnd(b.course,st,-1),z=platformEnd(b.course,st,1)
  if(incheon2(b.course,st))return incheon2Station(b,st,aprons,labels,f,gap,a,z)
  const inc=incheon1(b.course,st)
  if(inc){
    incheon1Station(b,st,aprons,labels,f,gap,a,z)
    catenary(b,st,aprons[0].left,aprons[1].right,false,inc==='shed')
    return
  }
  if(seohae(b.course,st)){
    seohaeStation(b,st,aprons,labels,f,a,z)
    catenary(b,st,aprons[0].left,aprons.at(-1)!.right,false,false)
    return
  }
  // Shinsa to Gwanggyo front view, 42:06–42:24. Enter the headhouse
  // before the glazed span. The two existing D19 stopping centres are
  // offset along the line. Their low-chainage ends meet at the mapped
  // station, so the hall sits just inside that edge on both courses.
  const gwanggyo=b.course.line.code==='Kg'&&st.stop.code==='D19'
  const hall=gwanggyo?a+7.45:st.d+5
  const access=gwanggyo?hall+5:gyeongwonAccess(b.course,st)??platformAccess(b.course,st)
  const university=konkuk(b.course,st)
  const island=sangbong(b.course.line.code,st.stop.code)
  if(!island&&!university&&(access===st.d||b.course.line.code==='Kh')&&!planULineHall(b.course,st,aprons,f))planUnderHall(b.course,st,aprons,f,access)
  // Konkuk University has stairs near both ends; the hall follows the last.
  if(university)planUnderHall(b.course,st,aprons,f,konkukAccess(st)[1])
  if(island&&aprons.length===1)planIslandHall(st,aprons[0],sangbongWells(b.course,st)[0],f)
  const ground=groundGate(b.course,st)
  const terminal=terminalGate(b.course,st),walkOut=!!terminal
  const entrances=walkOut?[]:university?konkukAccess(st):island?sangbongWells(b.course,st).map(w=>w.d):[access]
  // The shop and the drink machines take the middle of the Sangbong island.
  const taken=island?[...entrances,st.d]:entrances
  const gyeongwon=gyeongwonStation(b.course,st)
  const seobinggo=gyeongwon&&st.stop.code==='K112'
  // Wangsimni brings its own ceiling and clad piers, Sinchon its hall. The
  // shed at Eungbong spans the platforms from the outer walls.
  const sinchon=sinchonHall(b.course.line.code,st.stop.code)
  const coffers=sinchon||gyeongwon&&st.stop.code!=='K112'
  if(b.course.line.code==='K7'&&st.stop.code==='709')return jangamStation(b,st,aprons[0],labels,f)
  if(b.course.line.code==='K6'&&st.stop.code==='648')
    return sinnaeStation(b,st,aprons[0],labels,f,b.course.surfaceLevel(st.d)-b.course.frame(st.d).y)
  if(b.course.line.code==='K7'&&st.stop.code==='710'){
    const lo=Math.min(...aprons.map(p=>p.left)),hi=Math.max(...aprons.map(p=>p.right))
    dobongsanStation(b,st,aprons,labels,f,x=>stairs(b,st,x,f,labels,false,4.9,access))
    catenary(b,st,lo,hi,false,true)
    return
  }
  if(st.stop.code==='P144-1')return gwangmyeongStation(b,st,aprons,labels,f,gap,bench)
  if(b.course.line.code==='Ke'&&['A10','A11'].includes(st.stop.code))return airportStation(b,st,aprons,labels,a,z,f,gap,bench)
  if(arexSurface(b.course,st))return arexStation({b,st,aprons,labels,a,z,f,gap},(x,roof)=>stairs(b,st,x,f,labels,false,roof,access))
  if(b.course.line.code==='Km')return yangchonStation({b,st,aprons,labels,a,z,f,gap})
  if(maglevStop(b.course,st))return maglevStation({b,st,aprons,labels,a,z,f,gap},x=>stairs(b,st,x,f,labels,false,4.9,access))
  if(b.course.line.code==='K8'&&st.stop.code==='821')return namwiryeStation(b,st,aprons,labels,f,gap,bench)
  if(st.stop.code==='901'&&b.course.line.code==='K9'){
    gaehwa(b,st,gap,f,labels,bench)
    catenary(b,st,-2.53,gap+2.53,false,false)
    return
  }
  const hub=st.stop.name==='용산',grid=hub&&b.course.line.code.startsWith('Kc'),hanyang=st.stop.name==='한대앞'
  const noryangjin=st.stop.name==='노량진'&&!!b.course.track.han
  const seongsu=b.course.line.code.startsWith('K2')&&st.stop.name==='성수'
  const campus=b.course.line.code==='K2'&&st.stop.code==='209'
  if(campus&&aprons.length===2){
    const lo=aprons[0].left,hi=aprons[1].right
    b.sweep('cement',a,z,[[lo,-1.36],[lo,-.42],[hi,-.42],[hi,-1.36]],0x767771,2.2)
    hanyangSeoul(b,st,lo,hi,f)
    campusPlatforms(b,st,aprons,labels,f,access)
    for(const {left,right} of aprons)stairs(b,st,(left+right)/2,f,labels,false,f+3.02,access)
    catenary(b,st,lo,hi,false,true)
    return
  }
  const galmae=b.course.line.code.startsWith('Kf')&&st.stop.code==='P123'
  const cheonmasan=b.course.line.code.startsWith('Kf')&&st.stop.code==='P129'
  const uline=uLineWall(b.course.line.code,st.stop.code)
  const cover=lineShed(b.course,st),wings=butterfly(b.course,st),vault=vaulted(b.course,st),
    bow=arched(b.course,st),web=latticed(b.course,st)
  const sindap=b.course.line.code==='K2S'&&st.stop.code==='211-2'
  const yongdap=b.course.line.code==='K2S'&&st.stop.code==='211-1'
  const twin=aprons.length===2&&(st.siding==='outer'&&st.side>0||(/^K[cf]/.test(b.course.line.code)||b.course.line.code==='Kd'||gyeonggang&&st.stop.code==='K418')&&st.siding==='inner'||middlePair(b.course.line.code,st))
  const bosan=b.course.line.code.startsWith('K1')&&st.stop.code==='102'
  const hannam=hannamStation(b.course.line.code,st.stop.code)
  const own=stationRoof(b.course.line.code,st.stop.code)
  const light=uLineHall(b.course.line.code,st.stop.code),level=light&&!belowConcourse(st)
  const arch=!!cover||!!own||sinchon||light||hannam||gwanggyo||university||bosan||galmae||seongsu||gyeongwon&&!seobinggo
  const suin=['월곶','소래포구','인천논현','호구포','남동인더스파크','원인재'].includes(st.stop.name)
  const gyeongui=/^K[ci]/.test(b.course.line.code)
  const green=b.course.line.code.startsWith('K2')
  const common=stationSurvey(b.course.line.code,st.stop.code)
  // From 2^15 m the float32 vertex grid is 3.9 mm, and 7.8 mm from 2^16 m.
  // The normal 4–6 mm gap can then put a decal behind its board, as at
  // Asin, Yongmun, Cheonan or Namchuncheon.
  const origin=b.frame(st.d)
  const extra=Math.max(Math.abs(origin.x),Math.abs(origin.z))>=32768?.015:0
  const fascia=common.fascia??(seobinggo?0x277566:noryangjin?0x4284b4:green?0x337867:suin?0xa8adb1:gyeonggang?0xc7cdce:gyeongui?0xadb5b9:labels.korail?0x2e5986:0x546780)
  const gapOuter=gapAt(b.course,st.d),outside=Math.min(0,sidingAt(b.course,st.d))
  const lo=Math.min(...aprons.map(p=>p.left),outside-2.36),hi=Math.max(...aprons.map(p=>p.right),gapOuter-outside+2.36)
  const dome=suinRoof(b.course,st,lo,hi),gull=gullRoof(b.course,st),cut=sindun(b.course,st)
  const local=suinHall(b.course,st),darwol=local&&st.stop.code==='K259'
  const roof=hub?4.73:suin?5.42:gyeonggang?5.07:gyeongui?4.85:4.62
  const reach=(hi-lo)/2,above=(x:number)=>cover?shedHeight(cover,reach,Math.abs(x-(lo+hi)/2)):0
  if(middlePair(b.course.line.code,st))idleFill(b,st)
  const lobby=cheongnyangni(b.course.line.code,st.stop.code)
  if(lobby){
    cheongnyangniHall(b,st,lo,hi)
    cheongnyangniFloor(b,st,aprons.map(p=>(p.left+p.right)/2),f)
  }
  refugeWall(b,st)
  for(const {left,right,fence} of aprons){
    const w=right-left,center=(left+right)/2
    const side=left>0?1:-1
    const active=left<=st.edge+.05&&right>=-st.edge-.05
    // The active side and the opposite side exchange places when the course
    // reverses. A shared island receives only the common observations.
    const split=twin||st.layout==='side'&&st.side===-1&&(!st.siding||st.siding==='through')
    const dir=split?(active?b.course.dir:-b.course.dir):0
    const details=platformDetails(b.course.line.code,st.stop.code,dir)
    // Noryangjin: green beams under grey sheets over platform 1 (#472, #3332),
    // blue sheets on cream beams over the others (#32375, #33822).
    const survey={...common,...details,...(!noryangjin?{}:left===aprons[0].left?{ceiling:0x8c8288,beam:0x2f9468}:{ceiling:0x2f5480,beam:common.beam})}
    const plinth=details.baseHeight??.254
    for(const end of [a,z]){
      b.box('cement',end,center,(f-.51)/2,w,f+.51,.16,0x777875)
      b.box('granite',end,center,f-.085,w,.161,.18,0xc9ccc8)
      if(noryangjin&&end===st.d-b.course.dir*st.half)continue
      if(terminal&&Math.abs(end-terminal.d)<1){
        terminalRoom(b,end,terminal.out,left,right,f,labels.exit)
        continue
      }
      for(let j=0;j<4;j++)b.box('steel',end,center,f+.19+j*.31,w,.04,.04,0x899197)
      const n=Math.ceil(w/1.2)
      for(let j=0;j<=n;j++)b.box('steel',end,left+.043+j*(w-.086)/n,f+.56,.05,1.13,.06,0x888d90)
    }
    if(university&&dir===1){
      const at=st.d+b.course.dir*25
      b.box('steel',at,center,f+1.07,.74,2.14,.42,0xb2b0aa)
      b.box('rubber',at,center,f+.048,.77,.096,.45,0x222129)
      b.box('rubber',at,center,f+1.43,.68,1.31,.442,0x171920)
    }
    if(fence&&b.course.line.code==='K1S'&&st.stop.code==='P158'&&details.tile!==undefined){
      const x=fence<0?left:right,q=x-fence*.122
      b.sweep('base',a,z,[[x,-1.3],[x,roof],[q,roof],[q,f]],details.tile)
      for(const h of [f+.18,f+1.67])b.sweep('steel',a,z,[[q-fence*.017,h],[q-fence*.017,h+.046]],0x8c8e87)
      for(let d=a;d<z;d+=2.12)b.box('steel',d,q,(f+roof)/2,.021,roof-f,.013,0xb4b1a6)
    }else if(sindap&&dir===1){
      const x=fence<0?left:right
      sindapGarden(b,st,x,fence,f,ground)
      if(ground){
        groundHouse(b,st,x,fence,f,labels.exterior)
        // Rails between the house and the planted beds.
        for(const [u,v] of [[st.d-11,ground.d-ground.half],[ground.d+ground.half,st.d+11]])if(v-u>.5){
          for(const h of [.52,1.12])b.sweep('steel',u,v,[[x,f+h],[x,f+h+.045],[x-fence*.06,f+h+.045]],0x9aa3a4)
          for(let d=u;d<=v;d+=1.5)b.box('steel',d,x,f+.58,.07,1.16,.06,0x9aa3a4)
        }
      }
    }else if(fence&&university){
      konkukSide(b,a,z,gap,fence<0?left:right,fence,f,survey.tile,survey.ceiling,survey.beam)
    }else if(fence&&b.course.line.code==='KcS'&&st.stop.code==='P313'){
      // Seoul Station, Gyeongui platform: brown boards between dark posts.
      const x=fence<0?left:right,q=x-fence*.1
      b.sweep('cement',a,z,[[x,-1.3,.5],[x,f+.08],[q,f+.08],[q,f]],0x9b9c98,2)
      b.sweep('base',a,z,[[x,f+.08],[x,f+2.32],[q,f+2.32],[q,f+.08]],0x6d5444,2)
      for(let y=f+.27;y<f+2.3;y+=.19)b.sweep('base',a,z,[[q-fence*.006,y],[q-fence*.006,y+.022]],0x3a2c24)
      for(let d=a;d<=z;d+=2.45)b.box('paint',d,q-fence*.02,f+1.2,.07,2.4,.09,0x4a3a31)
    }else if(fence&&sangbongJungang(b.course.line.code,st.stop.code)){
      sangbongFence(b,a,z,fence<0?left:right,fence,f)
    }else if(fence&&/^Kc[ND]?$/.test(b.course.line.code)&&rearFence(b,st.stop.code,fence<0?left:right,fence,a,z,f)){
      // Drawn from photographs of this station.
    }else if(fence&&(galmae||cheonmasan)){
      // Galmae (2013) and Cheonmasan (2014), docs/photo-audit/northeast.md.
      // Both have a clear aisle. Only Galmae continues across the tracks.
      const x=fence<0?left:right
      if(galmae){
        const sill=f+1.16
        const pitch=finishPitch['wall-square']
        b.sweep('wall-square',a,z,[[x,-1.3],[x,sill],[x-fence*.14,sill],[x-fence*.14,f]],0xb9b4ae,pitch,3.2,undefined,undefined,false,undefined,Math.round(st.d/pitch)*pitch)
        const side:ProfilePoint[]=[[x,sill],[x-fence*.08,3.73],[x-fence*.36,4.88],[x-fence*.83,5.95]]
        b.sweep('glass',a,z,side,survey.tile??0x3977b2)
        for(let i=1;i<side.length;i++){
          const [u,y]=side[i-1],[v,h]=side[i]
          b.sweep('steel',a,z,[[u-fence*.044,y-.045],[u-fence*.044,y+.045],[u+fence*.026,y+.045]],0x687573)
          for(let d=a;d<z;d+=3.12)b.rod('paint',b.coord(d,u,y),b.coord(d,v,h),.089,0x63726f,.183)
        }
      }else{
        cheonmasanWall(b,a,z,x,fence,f,roof,survey.tile??0xe6e5dd,windowBays(a,z,st.d,access))
      }
    }else if(fence&&!gwanggyo&&!bosan&&!dome&&!cut&&!darwol&&!cover?.wall&&!windowWall(b,st,fence<0?left:right,fence,a,z,f,own?.wall??(light?uLineEave:cover?above(fence<0?left:right):roof),survey.tile,labels.upright)){
      const x=fence<0?left:right
      // Ichon and Eungbong have upright bars between two rails. So do Daeyami,
      // Banwol and Gojan, above a lower kerb (18516, 30012 and 28004).
      const low=b.course.line.code==='K4'&&['446','447','451'].includes(st.stop.code)
      const bars=low||b.course.line.code==='Kc'&&['K111','K115'].includes(st.stop.code)||['P133','P136'].includes(st.stop.code),kerb=low?.14:.32,foot=low?.24:.42
      b.sweep('cement',a,z,[[x,-1.3,.5],[x,f+kerb],[x-fence*.16,f+kerb],[x-fence*.16,f]],0x9b9c98,2)
      // Sangcheon (510) and Baegyang-ri (20483) have them as well.
      for(const h of bars?[foot,1.27]:[.52,.89,1.27])b.sweep('steel',a,z,[[x,f+h],[x,f+h+.042],[x-fence*.062,f+h+.042]],0x858d93)
      for(let d=a;d<z;d+=1.8)b.box('steel',d,x,f+.8,.091,1.12,.063,0x8d9499)
      if(bars)for(let d=a+.15;d<z;d+=.15)
        b.quad('steel',b.coord(d-.012,x,f+foot+.02),b.coord(d+.012,x,f+foot+.02),b.coord(d+.012,x,f+1.29),b.coord(d-.012,x,f+1.29),0xaeb4b8)
    }
    const exposed=!arch&&!cheonmasan&&!dome&&!gull&&!suin&&!hub&&(yongdap||railwayOpen(b.course.line.code))&&!survey.mesh&&!survey.louver&&!coveredStops.has(st.stop.name)
    const high=gyeonggang?vaultLength(st.stop.name):0
    const span=w+(gyeonggang||gyeongui?1.23:noryangjin&&fence===b.course.dir?0:.68)
    if(dome){
      // The shared hall is built once after the platforms.
    }else if(gull){
      if(cut)for(const [from,to,open] of sindunRoof(b.course,st,a,z))
        gullCanopy(b,st,gull,from,to,left,right,f,access,plinth,{...open,side:fence},undefined,labels.pole)
      else gullCanopy(b,st,gull,a,z,left,right,f,access,plinth,undefined,local?[access-6,access+6]:undefined,labels.pole)
    }else if(suin){
      curvedCanopy(b,a,z,left-.86,right+.86,roof,.64,survey.beam??0x7d8384)
      if(fence){
        const x=fence<0?left:right
        b.sweep('glass',a,z,[[x,f+.33],[x,roof]],0xa9dacf)
        for(let d=a;d<=z;d+=3.24)b.box('base',d,x,(roof+f)/2,.14,roof-f,.114,0xa7aeb1)
      }
    }else if(wings)butterflyRoof(b,a,z,center,span,survey.ceiling??0x416459,survey.beam??0x978873)
    else if(vault)vaultRoof(b,a,z,center,span,roof,survey.beam??0x579681,fascia)
    else if(bow)archRoof(b,a,z,center,span,roof,survey.ceiling??0x35496b,survey.beam??0x898884,fascia)
    else if(web)latticeRoof(b,a,z,center,span,roof,survey.ceiling??0x5f6a68,survey.beam??0x999084,fascia)
    else if(!arch){
      const prof:ProfilePoint[]=[[center-span/2,roof+.22],[center,roof+.48],[center+span/2,roof+.22],
        [center+span/2,roof,.66],[center,roof,.92],[center-span/2,roof,.66]]
      // The surveyed ceiling is the underside. The weather skin keeps its own colour.
      const cover=prof.slice(0,4),soffit=prof.slice(3)
      if(exposed)soffit[1]=[center,roof+.2,.8]
      const panel=(start:number,end:number)=>{
        if(sindap){
          const n=Math.ceil((end-start)/5.9),pitch=(end-start)/n
          for(let j=0;j<n;j++){
            const d=start+j*pitch,u=d+pitch/2
            for(const [from,to] of [[d,u-.62],[u+.62,d+pitch]]){
              b.sweep('base',from,to,cover,0x5d6061)
              b.sweep('base',from,to,soffit,survey.ceiling??0x5d6061)
            }
            b.sweep(finish(b.kit,'sheeting'),u-.62,u+.62,prof,0x4fd0ea,repeats.sheeting)
          }
          for(const offset of [-1.29,-.87,.87,1.29]){
            const x=center+offset
            b.sweep('steel',start,end,[[x-.034,roof],[x-.034,roof-.075],[x+.034,roof-.075],[x+.034,roof]],0x9c9c92)
          }
        }else{
          const skin=hub?0x626568:0x858c8c
          b.sweep('base',start,end,cover,skin)
          // Light from the tubes and the pale floor (#19178).
          if(hub&&b.course.line.code.startsWith('K1')){
            b.sweep('base',start,end,soffit,survey.ceiling??skin,1,3.2,undefined,()=>2.3)
            // Wide dark joints between the panels. Pitch read off #19178.
            const lower=soffit.map((p):ProfilePoint=>[p[0],p[1]-.012,p[2]??1]),joint=0x5c5f64
            const first=Math.ceil((start-st.d)/1.9),half=span/2
            for(let i=first;st.d+i*1.9<end-.1;i++)if(st.d+i*1.9>start+.1)
              b.sweep('base',st.d+i*1.9-.1,st.d+i*1.9+.1,lower,joint,1,3.2,undefined,()=>1.7)
            for(const k of [-.75,-.45,-.15,.15,.45,.75]){
              const y=roof-.012,u=center+k*half
              b.sweep('base',start,end,[[u-.1,y],[u+.1,y]],joint,1,3.2,undefined,()=>1.7)
            }
          }
          else if(lobby){
            // Pale panels in the light of the tubes (3957, 42009).
            b.sweep('base',start,end,soffit,survey.ceiling??skin,1,3.2,undefined,()=>2.6)
            for(const k of [-.5,0,.5]){
              const x=center+k*span/2
              b.sweep('base',start,end,[[x+.012,roof-.008],[x-.012,roof-.008]],0x6c6a66,1,3.2)
            }
            for(let d=start+1.8;d<end-.2;d+=1.8)b.sweep('base',d-.012,d+.012,[[center+span/2,roof-.008],[center-span/2,roof-.008]],0x6c6a66)
          }
          else if(cheonmasan)cheonmasanCeiling(b,start,end,center-span/2,center+span/2,roof,survey.ceiling??0xd9dcde,st.d)
          else if(!exposed)b.sweep('base',start,end,soffit,survey.ceiling??skin)
          else{
            // Folded deck on purlins. Its ribs run down the slope.
            // The pale platform and ballast light it from below.
            b.sweep('roof-deck',start,end,soffit,survey.ceiling??skin,.8,3.2,undefined,()=>2.6)
            for(const s of [-1,1])for(const k of [.2,.52,.84]){
              const x=center+s*k*span/2,y=roof+.2*(1-k)
              b.sweep('steel',start,end,[[x-.035,y],[x-.035,y-.09],[x+.035,y-.09],[x+.035,y]],survey.beam??0x8b9294)
            }
          }
        }
        if(grid){
          // Pale panels between flat grey strips.
          const strips=Math.round(span/1.75),u=span/strips,n=Math.round((end-start)/1.9),l=(end-start)/n
          b.sweep('base',start,end,[[center+span/2,roof-.008,4],[center-span/2,roof-.008,4]],0xaeaca6)
          for(let j=1;j<strips;j++){
            const x=center-span/2+j*u
            b.sweep('base',start,end,[[x+.15,roof-.012,3.4],[x-.15,roof-.012,3.4]],0x5c5e5e)
          }
          for(let j=0;j<n;j++){
            const d=start+(j+.5)*l
            b.sweep('base',d-.15,d+.15,[[center+span/2,roof-.016,3.4],[center-span/2,roof-.016,3.4]],0x5c5e5e)
          }
        }
        // Ceiling strips stop at the stairwell cutout. The spacing is
        // estimated from the platform width, independent of track curvature.
        if(survey.mesh||survey.louver){
          const color=survey.beam??0xadb5b9
          const count=Math.ceil(w/(survey.louver?.22:.61)),pitch=w/count
          for(let j=0;j<count;j++){
            const x=left+(j+.5)*pitch
            b.sweep('paint',start,end,[[x-.024,roof],[x-.024,roof-.094],[x+.024,roof-.094],[x+.024,roof]],color)
          }
          if(survey.mesh)for(let d=start+pitch/2;d<end;d+=pitch)
            b.box('paint',d,center,roof-.052,w,.103,.04,color)
        }
      }
      // Samdong and Gyeonggi Gwangju open into one high vault in the middle.
      if(high){
        panel(a,st.d-high)
        panel(st.d+high,z)
      }else if(belowConcourse(st)||noryangjin)panel(a,z)
      else{
        panel(a,access-6);panel(access+6,z)
        for(const dir of [-1,1]){
          const l=center+dir*1.17,r=center+dir*span/2
          b.sweep('base',access-6,access+6,[[l,roof],[l,roof+.21],[r,roof+.21],[r,roof]],0x858c8c)
          b.sweep('base',access-6,access+6,[[r,roof],[l,roof]],survey.ceiling??0x858c8c)
        }
      }
      for(const d of [a,z]){
        b.box('paint',d,center,roof+.126,span,.32,.12,fascia)
        b.box('steel',d,center,roof-.039,span,.041,.14,0x919698)
      }
      for(const s of [-1,1]){
        const x=center+s*span/2
        for(const [u,v] of high?[[a,st.d-high],[st.d+high,z]]:[[a,z]]){
          b.sweep('paint',u,v,[[x,roof-.064,.52],[x,roof+.244],[x-s*.07,roof+.244]],hub&&survey.fascia===undefined?0x51565d:fascia)
          for(const off of [.1,.19,.31])b.sweep('steel',u,v,[[x+s*.022,roof+off-.083],[x+s*.022,roof+off-.064]],0xbcc0c1)
        }
      }
    }
    const h=dome?dome.at(center)-.34:gull?gull.at(center+w*.36,center,w/2)-.16:sinchon?sinchonCeiling:bosan?6.23:hannam?5.4:own?own.h:light?5.9:cover?cover.hang:wings?valley-.3:arch?5.52:roof
    const tube=unlitByDay(b.course.line.code)?'canopy-lamp':'lamp'
    // Cheongnyangni: pairs of short tubes across the ceiling as well (#4223).
    // Their pitch is an estimate.
    if(lobby)for(let d=a+3.6;d<z-2;d+=7.2){
      if(Math.abs(d-access)<8)continue
      for(const o of [-.68,.68])b.box(tube,d,center+o,h-.05,.16,.06,1.2,0xdce8f9)
    }
    if(!bosan&&!light&&!sinchon)for(const s of cheonmasan?[fence||1]:[-1,1]){
      const x=center+s*(w/2-1.08)
      // Single floodlights on the columns, see below.
      if(survey.lights==='flood')continue
      if(!cheonmasan)b.sweep('steel',a,z,[[x-.11,h-.27],[x-.11,h-.18],[x+.11,h-.18],[x+.11,h-.27]],0x83878b)
      if(survey.lights==='line')b.sweep(tube,a,z,[[x-.072,h-.267],[x-.072,h-.314],[x+.072,h-.314],[x+.072,h-.267]],0xdce8f9)
      // Single tubes with a gap of their own length (26726, 4780, 4746).
      else if(survey.lights==='dash')for(let d=a+1.2;d<z-1;d+=2.3)b.box(tube,d,x,h-.29,.144,.047,1.24,0xdce8f9)
      else for(let d=a+1.5;d<z-1;d+=2.95){
        if(survey.lights==='disc')b.pole(tube,d,x,h-.29,.19,.047,0xdce8f9)
        else if(survey.lights==='cross')b.box(tube,d,x,h-.29,1.32,.047,.144,0xdce8f9)
        else if(survey.lights==='panel')b.box(tube,d,x,h-.29,.48,.047,.48,0xdce8f9)
        else b.box(tube,d,x,h-.29,.144,.047,2.79,0xdce8f9)
        // Under the hall the trunking hangs from the slab.
        if(cut&&sindunHall(b.course,st,d))b.box('steel',d,x,(h+6.25)/2,.03,6.61-h,.03,0x83878b)
      }
      if(arch||dome||gull||wings||vault||bow||web||cheonmasan)continue
      const gutter=center+s*(span/2-.09)
      b.sweep('steel',a,z,[[gutter-.095,h-.02],[gutter-.08,h-.106],[gutter+.075,h-.106],[gutter+.096,h-.02]],0x747c80)
      const tray=x+s*.34
      b.sweep('base',a,z,[[tray-.06,h-.21],[tray-.042,h-.301],[tray+.042,h-.301],[tray+.06,h-.21]],0x555c61)
      for(const k of [-1,1]){
        const u=tray+k*.107
        b.sweep('paint',a,z,[[u-.025,h-.248],[u,h-.281],[u+.024,h-.248],[u,h-.217]],k===1?0x805340:0x6e7470)
      }
    }
    const bays=Math.ceil((z-a)/7.3),pitch=(z-a)/bays
    let vended=false,roomed=false
    for(let i=0;i<bays;i++){
      const d=a+(i+.5)*pitch
      if(!coffers&&!lobby&&!cheonmasan&&!hannam&&!own&&!light&&!bosan&&!dome&&!gull&&!cover&&!wings&&!bow&&!web&&!(high===36&&Math.abs(d-st.d)<high)&&(noryangjin||belowConcourse(st)||Math.abs(d-access)>5.95)&&!(gwanggyo&&d>hall+6.81)){
        if(exposed)for(const s of [-1,1]){
          // Two H beams rise to the post and carry the purlins.
          const x=center+s*span/4,tilt=-s*Math.atan(.4/span)
          b.box('base',d,x,h-.12,span/2,.2,.05,survey.beam??0x7d8486,0,0,tilt)
          b.box('steel',d,x,h-.225,span/2,.03,.2,survey.beam??0x848b8c,0,0,tilt)
        }else{
          b.box('base',d,center,h-.11,span,.206,.118,survey.beam??0x606367)
          b.box('steel',d,center,h-.199,span,.034,.216,survey.beam??0x848b8c)
        }
      }
      // The posts stand against the windows and leave the aisle open.
      const wallPost=fence<0?left+.36:right-.36
      const stairBay=!noryangjin&&taken.some(at=>Math.abs(d-at)<11)
      if(gwanggyo&&!stairBay){
        gwanggyoRib(b,d,lo,hi,fence,f,[-1,1].map(s=>center+s*(w/2-1.08)),survey.beam??0xbabbb9)
      }
      if(sindap&&!stairBay){
        const x=center-side*.54
        b.pole('chrome',d,x,(f+h)/2,.092,h-f,0xd3d3ce)
        b.pole('steel',d,x,f+.072,.146,.145,0xa3a59f)
        for(const t of [-1,1]){
          b.box('steel',d,x+t*.28,h-.82,.365,.18,.41,0xbab9b1)
          b.box('lamp',d,x+t*.28,h-.915,.321,.044,.38,0xffefd9)
        }
      }
      if(cheonmasan){
        if(!stairBay&&!windowBays(a,z,st.d,access).some(([u,v])=>d>u-.3&&d<v+.3))cheonmasanBrace(b,d,fence<0?left:right,fence,h)
      }
      if(galmae&&!stairBay){
        // Lamp posts stand free of the roof (18828, 4570, 33643).
        tubePost(b,d,center,f,f+3.9,true)
        if(labels.upright)for(const k of [-1,1])nameStrip(b,labels.upright,d,center,f+2.05,.2,k)
      }
      // Yeoncheon has paired supports narrowing into a single row.
      // Estimate the transition outside the stair bays; retain 1.7 m to each edge.
      const paired=own?.pair||st.stop.code==='100-3'&&w>=5.6&&Math.abs(d-access)<27
      const offset=own?.pair&&(island||!stairBay)?pairOf(own):stairBay?1.41:Math.min(1.96,w/2-1.7)
      if(uline){
        const x=(fence<0?left:right)-fence*.28
        b.box('paint',d,x,(f+uLineEave)/2,.44,uLineEave-f,.49,survey.postColor??0xadbac0)
        b.box('steel',d,x,f+plinth/2,.45,plinth,.51,survey.base??0x868b91)
        b.box('rubber',d,x-fence*.227,uLineEave-.97,.027,.31,.086,0x343336)
        b.face(labels.pole,d,x-fence*.232,f+1.72,.34,1.24,-fence*HALF)
      }
      const croft=undercroft(b.course,st),off=Math.abs(d-access)
      // White floodlights look down on both sides of each column under the
      // roof at Seobinggo, Hannam, Jungnang, Gangmae, Yadang and Geumchon
      // (32697, 4750, 30435, 30283, 19367, 32941), and on the pipes at Ungilsan (33555).
      if(survey.lights==='flood'&&!stairBay)for(const s of own?.wallPosts?[fence||1]:[-1,1]){
        // Without columns they stand out from the posts of the outer wall.
        const foot=own?.wallPosts?(s<0?left:right)-s*.1:center
        const lamp=foot+(own?.wallPosts?-s:s)*Math.min(.95,w/2-.7),y=Math.min(h-.42,f+3.35)
        b.box('steel',d,lamp,y+.045,.4,.05,.3,0xb9bdbf)
        b.box(tube,d,lamp,y,.34,.045,.24,0xf2f5ff)
        b.box('steel',d,(lamp+foot)/2,y+.085,Math.abs(lamp-foot),.035,.04,0x8d9295)
      }
      // White drums carry the station building over the platforms of Oido.
      const drums=!stairBay&&off<24&&b.course.line.code==='K4'&&st.stop.code==='456'
      const clear=high===36&&Math.abs(d-st.d)<high||croft&&off>6.1&&off<croft+.3||drums
      if(drums)for(const k of [-1,1]){
        const x=center+k*Math.min(1.75,w/2-1.9)
        b.pole('paint',d,x,(f+h)/2,.36,h-f,0xdedfdc);b.pole('steel',d,x,f+.11,.375,.22,0xa3a6a6)
      }
      const xs=clear||gwanggyo&&!stairBay||coffers||light||own?.wallPosts||(own?.lattice||own?.tubes||own?.twin||own?.mast)&&!stairBay||uline||dome||gull||bosan||galmae||cheonmasan||cover&&(cover.posts==='none'||typeof cover.posts==='number'&&cover.posts!==dir)?[]:
        !stairBay&&(cover?.posts==='edge'||cover?.posts==='wall')?[center+side*(w/2-1.72)*(cover.posts==='wall'?1:-1)]:stairBay||paired?[center-offset,center+offset]:yongdap&&fence?[center+fence*(w/2-1.25)]:[center]
      for(const x of xs){
        const samdong=gyeonggang&&st.stop.code==='K412'
        const drum=typeof cover?.posts==='number'
        const r=hub?.38:drum?.44:cover?.column?cover.column:seongsu?.27:deckHall(b.course,st)?.42:samdong?.3:(st.stop.code==='K111'||seobinggo)&&b.course.line.code==='Kc'?.36:own?.shaft!==undefined?own.shaft:own?.polished?.3:lobby?stairBay?.26:.45:.192,top=lobby?!stairBay&&Math.abs(d-st.d)<hallDeck.reach-1?hallDeck.under:h:cover?underDeckHall(b.course,st,d)?6.46:above(x)-(cover.column?.02:.2):bow||web?h+.1:h
        if(seongsu){
          // Polished sleeves to just above the signs, green steel beyond.
          const sleeve=f+2.72
          b.pole('base',d,x,(f+sleeve)/2,.27,sleeve-f,0xa9adae)
          b.box('paint',d,x,(sleeve+7.64)/2,.3,7.64-sleeve,.3,survey.beam??0x237046)
          for(const u of [f+1.36,sleeve])b.pole('steel',d,x,u,.275,.03,0x7d8384)
          for(const k of [-1,1])b.rod('paint',b.coord(d,x,5.36),b.coord(d,x+k*1.48,7.42),.084,survey.beam??0x326d48,.154)
        }else if(grid){
          b.box('base',d,x,(h+f)/2,.76,h-f,.76,0xe6e4de)
          b.box('base',d,x,f+.62,.79,1.24,.79,0x8f8c80)
          b.box('base',d,x,h-.3,1.15,.36,.9,0xe6e4de)
        }else if(hub&&survey.round===false)b.box('base',d,x,(h+f)/2,.92,h-f,.92,survey.postColor??0xd6d6d0)
        else if(hub)b.pole('base',d,x,(h+f)/2,r,h-f,survey.postColor??0xd6d6d0)
        else if(seobinggo){
          // Satin steel sleeves up to the girders (26736, 33971).
          b.pole('steel',d,x,(h+f)/2,r,h-f,survey.postColor??0xb9bcbe)
          b.pole('paint',d,x,f+1.78,r+.006,.45,survey.band??0x285b86)
        }
        else if(drum){
          // White drums around the foot of the square Dongjak columns.
          b.pole('paint',d,x,f+1.03,r,2.06,survey.postColor??0xe2ded8)
          b.box('paint',d,x,(top+f+2.06)/2,.3,top-f-2.06,.3,cover!.steel)
        }else if(survey.round!==undefined){
          const color=survey.postColor??(hanyang?0x38828a:0x909493)
          if(survey.round)b.pole(own?.polished?'chrome':'paint',d,x,(top+f)/2,r,top-f,color)
          else b.box('paint',d,x,(top+f)/2,r*2,top-f,r*2,color)
        }else{
          b.box('paint',d,x,(top+f)/2,.25,top-f,.29,survey.postColor??(hanyang?0x38828a:0x909493))
          for(const o of [-1,1])b.box('steel',d+o*.144,x,(top+f)/2,.37,top-f,.037,survey.postColor??0xaeb5b5)
          if(!stairBay&&!cover&&!wings&&i%4===0){
            const drain=d+.25
            b.pole('base',drain,x,(f+h-.42)/2,.071,h-f-.42,0x798487)
            for(const t of [.25,1.24,2.24])b.pole('steel',drain,x,f+t,.083,.048,0xb9c1bd)
            for(const s of [-1,1]){
              const e=center+s*(span/2-.1)
              b.rod('base',b.coord(drain,x,h-.42),b.coord(drain,e,h-.066),.052,0x777d7f)
            }
          }
        }
        if(university){
          // Bright sleeves stand around the lower half of the painted posts.
          b.pole('base',d,x,f+1,.3,2,0xb3b7b7)
          b.pole('rubber',d,x,f+.05,.31,.1,0x2b2c2e)
        }
        const square=survey.round===false&&!drum&&!university&&!seongsu&&!hub&&!seobinggo
        if((st.stop.code==='K111'||seobinggo)&&b.course.line.code==='Kc'||st.stop.code==='P122'){
          // Square stone under each column at Ichon, Seobinggo and Sinnae
          // (650, 26736, 7053).
          b.box('base',d,x,f+plinth/2,1,plinth,1,survey.base??0xa29c95)
        }else if(hub&&survey.round===false)b.box('steel',d,x,f+plinth/2,.96,plinth,.96,survey.base??0x717a82)
        else if(square)b.box('steel',d,x,f+plinth/2,2*r+.062,plinth,2*r+.062,survey.base??0x717a82)
        else if(!university&&!grid)b.pole('steel',d,x,f+plinth/2,r+.031,plinth,survey.base??0x717a82)
        const stripes=postStripes[stationKey(b.course.line.code,st.stop.code)]
        if(stripes)for(const [at,deep,color] of stripes)b.box('paint',d,x,f+at,2*r+.016,deep,2*r+.016,color)
        else if(survey.band!==undefined&&/^KcS?$/.test(b.course.line.code)&&st.stop.code==='K321'){
          // Neunggok: three narrow yellow rings below the name (24345, 41488).
          for(const y of [1.14,1.32,1.5])b.pole('paint',d,x,f+y,r+.005,.055,survey.band)
        }else if(survey.band!==undefined&&!seobinggo){
          if(square||survey.round===undefined&&!hub&&!seongsu&&!drum)b.box('paint',d,x,f+1.6,2*r+.016,.36,2*r+.016,survey.band)
          else b.pole('paint',d,x,f+1.6,r+.008,.36,survey.band)
          // Surisan stacks red, orange and yellow on the green posts.
          if(b.course.line.code==='K4'&&st.stop.code==='445')for(const [o,c] of [[.12,0xc23a2e],[0,0xd97a2a],[-.12,0xe3b83a]])b.box('paint',d,x,f+1.6+o,2*r+.024,.12,2*r+.024,c)
        }
        // Keep the shade on the platform where a stair pushes the columns outwards.
        b.face('shadow',d,x,f+.036,Math.min(2.16,2*(Math.min(x-left,right-x)-.04)),2.8,0,0xffffff,-HALF)
        if(bow&&xs.length===1)archArms(b,d,x,span,h,survey.beam??0x898884)
        for(const o of [-1,1]){
          // Between the posts beside a stair, a brace would bar the way up.
          if(stairBay&&(x-center)*o<0)continue
          if(!hub&&!seongsu&&!paired&&!own&&!deckHall(b.course,st)&&!cover&&!wings&&!bow&&!web){
            if(samdong)samdongArm(b,d,x,h,o,stairBay?1.05:Math.min(2.3,w/2-.5),survey.beam??0x8fa3a0)
            else if(survey.brace&&!stairBay){
              // Stop the knee braces inside the platform, clear of the door heads.
              const reach=Math.min(1.94,w/2-.56),color=survey.beam??0x777d83
              b.rod('paint',b.coord(d,x,h-.96),b.coord(d,x+o*reach,h-.17),.084,color,.153)
              b.rod('paint',b.coord(d,x+o*reach*.55,h-.53),b.coord(d,x+o*reach*.55,h-.18),.046,color,.091)
            }else b.rod('steel',b.coord(d,x,h-.88),b.coord(d,x+o*1.23,h-.18),.06,survey.beam??0x777d83,.118)
          }
          if(stairBay||university||yongdap||sindap)continue
          if(labels.upright){
            if(grid)continue
            // Most strips face the tracks. Those of Munsan, Seobinggo and
            // Digital Media City look along the platform (#46835, #18817, #28971).
            const along=['K335','K112','K316'].includes(st.stop.code)
            const round=survey.round!==false,wide=own?.cladding?.37:r,bent=round&&wide<.24
            nameStrip(b,labels.upright,d,x,f+(survey.band?2.45:2.2),bent||!round?wide:wide-.018,o,along,bent)
            continue
          }
          const q=x+o*(r+.024)
          b.box('base',d,q,f+1.6,.06,.586,.45,0x8f9395)
          b.face(labels.pole,d,q+o*(.035+extra),f+1.6,.414,.55,o*HALF)
        }
      }
      if(stairBay||i===bays-1)continue
      if(gull&&!fence&&gull.plan.room!==undefined&&Math.abs(d+pitch/2-gullRoomAt(b.course,st))<6)continue
      if(b.course.line.code==='Kc'&&['K112','K113','K115'].includes(st.stop.code)&&Math.abs(d+pitch/2-access)>13){
        // Glass waiting room, a grey drink machine and its stock cabinet
        // (#39928, #39947, #39957). Their places along it are estimates.
        // Either gives way to the stairs and takes the next free bay.
        if(i>=5&&!roomed){waitingRoom(b,d+pitch/2,center,f,0xa8bcc0);roomed=true}
        else if(i>=bays-7&&!vended){vended=true;vendors(b,d+pitch/2,center+(fence?fence*(w/2-.75):0),f,fence?-fence:side,2,[st.stop.code==='K113'?0xd8d0b4:0xc3c6c7,0xb4b8bb],true)}
      }
      // Cheongnyangni: a drink and a coffee machine (40118).
      if(lobby&&!vended&&i>=bays-7&&Math.abs(d+pitch/2-access)>13){vended=true;vendors(b,d+pitch/2,center,f,side,2,[0xaab0b3,0x7f8589])}
      const mid=d+pitch/2
      if(cover?.booth&&fence&&i===bays-5){
        waitingBooth(b,mid,center+fence*(w*.5-.12),fence,f,cover.booth)
        continue
      }
      const key=stationKey(b.course.line.code,st.stop.code)
      // The same place on the ground from either direction.
      const bay=b.course.dir>0?i:bays-2-i
      if(fence&&bay===4&&platformLifts.has(key)){
        platformLift(b,mid,center,f,h-.2,b.course.dir)
        continue
      }
      if(fence&&bay%9===4&&key in wallLockers)wallLocker(b,mid-b.course.dir*2.75,center+fence*(w*.5-.42),fence,f,wallLockers[key])
      if(wings&&st.stop.code==='319'&&i===bays-4){
        steelRoom(b,mid,center,f)
        continue
      }
      // Single lit drink machines stand between the columns of Yongsan.
      if(grid&&(i===5||i===bays-6)&&i%3===2&&Math.abs(mid-access)>13)vendors(b,mid,center,f,side,1,[0xe0dcae])
      if(uline&&!vended){
        vendors(b,d+pitch/2+.62,(fence<0?left:right)-fence*.55,f,-fence,1)
        vended=true
        // Seats against the wall beyond each end of the stairs.
        for(const at of [d+1.1,a+z-d-1.1])bench(at,(fence<0?left:right)-fence*.95,fence)
        if(!level)uLineLift(b,st.d+10.9,wellCentre(b.course,st,left,right),fence,f)
        uLineBoard(b,st.d+3.4,(fence<0?left:right)-fence*3.6,f)
      }
      // U Line stations are named on the columns and door heads only.
      const ribbon=fence?windowStrip(b.course.line.code,st.stop.code):undefined
      if(i%3===0&&ribbon!==undefined&&labels.plaque){
        // A blue strip on slim posts runs past the capsule, before the windows.
        const {width,height}=labels.plaque,x=center+fence*(w*.5-.3),y=f+1.72,past=stripReach(st.stop.code),reach=width/2+past
        b.box('strip',mid,x,y,.05,.24,reach*2,tint(ribbon,.647))
        if(past)for(const o of [-reach+.3,-width*.3,width*.3,reach-.3])b.box('steel',mid+o,x+fence*.06,f+.92,.06,1.84,.06,0xa9acac)
        b.face(labels.nameFor(fence!==st.side),mid,x-fence*.036,y,width,height,-fence*HALF)
      }else if(i%3===0&&!uline){
        // Korail hangs its boards from the canopy. Seoul Station stands them by the fence.
        const hung=/^K[4cf]$/.test(b.course.line.code)?labels.plaque:undefined,wide=hung?.width??3.38,high=hung?.height??.704
        const suspended=gyeonggang||!!hung&&st.stop.code!=='P313'||labels.korail&&(!fence||/^K[cf]/.test(b.course.line.code)&&st.stop.code!=='P313')
        // Sindundoyechon has them on the stone wall (photographs 675 and 6087).
        const mounted=cut&&!!fence
        // Refuge islands carry one board above either edge, read from the middle
        // (#3032, #391, #2880, #3175).
        for(const e of labels.refugeHeaders&&!fence?[-1,1]:[0]){
          const x=mounted?center+fence*(w*.5-.12):e?center+e*(w*.5-.91):suspended&&fence?center+fence*(w*.5-.91):fence?center+fence*(w*.5-.26):center
          const y=mounted?f+2.1:suspended?Math.min(h-.85,f+2.68):f+1.64
          const bar=suspended?h:f
          const board=fence&&!hung?labels.plaque:undefined
          if(board){
            const q=x-fence*.02
            b.box('paint',mid,q,y,.05,.2,(board.width??3.4)+.04,0x1d6f46)
            b.face(labels.nameFor(fence!==st.side),mid,q-fence*.035,y,board.width??3.4,board.height??.68,-fence*HALF)
          }else b.box('steel',mid,x,y,.136,high+.076,wide+.11,0x4a5055)
          for(const o of board?[]:[-1,1]){
            if(!mounted)b.box('steel',mid+o*wide*.373,x,(y+bar)/2,.063,Math.abs(bar-y),.063,0x888d92)
            const far=labels.refugeHeaders?(x>gapAt(b.course,st.d)/2)!==st.side>0:o===st.side
            if(o!==(e||fence))b.face(labels.nameFor(far,!!labels.refugeHeaders&&(o===st.side)!==far),mid,x+o*(.072+extra),y,wide,high,o*HALF)
          }
        }
      }else if(i%3===1&&!(gyeonggang&&Math.abs(Math.abs(mid-st.d)-20)<5))bench(mid,gwanggyo?wallPost-fence*.35:center+(fence&&windowSeat(stationKey(b.course.line.code,st.stop.code))?fence*(w*.5-.42):0),side)
      else if(i%6===2&&active){
        const x=center+(fence?fence*(w*.5-.26):0)
        b.box('steel',mid,x,f+1.36,.14,1.48,1.48,0x575c63)
        for(const o of [-1,1]){
          b.box('steel',mid+o*.51,x,f+.33,.074,.66,.074,0x777f86)
          if(o!==fence)b.face(labels.ads[(i/2+(o+1))%4],mid,x+o*(.075+extra),f+1.36,1.4,1.4,o*HALF)
        }
      }
      if(active&&labels.guide&&!hub&&i%2===0&&i%6!==0)hangGuide(b,labels.guide,d+.86,center,w,side,Math.min(h-.84,f+2.67),h,extra)
      else if(active&&i%2===0&&(!gyeonggang||i%6===0)){
        const screen=i%6===0,sign=screen?labels.led:labels.platform
        const x=center-side*(gull?1.5:.55)
        const y=Math.min(h-.84,f+2.67)
        const at=d+(sindap?1.47:.86)
        b.box('rubber',at,x,y,2.49,screen?.756:.576,.17,0x22272b)
        for(const o of [-1,1]){
          const arrow=screen?undefined:labels.hubs?.near[side*b.course.layoutSign(at)*o<0?0:1]
          b.face(arrow??sign,at+o*(.091+extra),x,y,2.38,screen?.67:.484,o>0?PI:0)
          b.box('steel',at,x+o*.83,(h+y)/2,.035,h-y,.035,0x74787b)
        }
      }
    }
    if(yongdap&&dir===1){
      const x=center+side*2.34,d=st.d+15.1*b.course.dir
      b.box('steel',d,x,f+.98,.33,1.96,.46,0xbbbdbe)
      b.box('paint',d,x-side*.175,f+1.04,.032,1.81,.322,0xc82e32)
      b.box('rubber',d,x-side*.196,f+1.26,.024,.34,.19,0x292f32)
      for(const y of [.81,.95])b.box('paint',d,x-side*.197,f+y,.026,.052,.075,0xe4e4e4)
      const q=d-1.82*b.course.dir
      b.box('paint',q,x,f+.93,.65,1.86,.88,0x244b78)
      b.box('steel',q,x-side*.17,f+.81,.68,1.62,.866,0xa6aab1)
      b.box('rubber',q,x-side*.52,f+1.29,.042,.37,.53,0x27333d)
      b.box('steel',q,x-side*.58,f+1.04,.217,.051,.79,0x666d73)
    }
    if(island)sangbongIsland(b,st,center,f,h,labels.exit)
    else if(!noryangjin&&!gyeongwon&&!cut&&!(light&&level)&&!levelGates(b.course,st))for(const at of entrances){
      stairs(b,st,wellCentre(b.course,st,left,right),f,labels,hub,h,at)
      // Tile the sides of the existing stepped core. Leave its treads and
      // landings unchanged and keep these panels inside the stair rails.
      if(details.tile!==undefined&&(hub||st.stop.code==='103'&&b.course.line.code.startsWith('K1'))){
        for(const side of [-1,1]){
          const x=center+side*1.085,y=f+1.045
          b.box('base',at+1.77,x,y,.032,2.09,8.42,details.tile)
          for(let j=1;j<=5;j++)b.box('steel',at+1.77,x+side*.023,f+.337*j,.016,.013,8.42,0x9d9c94)
          for(let j=0;j<=13;j++)b.box('steel',at-2.28+j*.62,x+side*.023,y,.015,2.09,.01,0x9d9c94)
        }
      }
    }
  }
  if(university)konkukHall(b,st,lo,hi,f)
  else if(!(b.course.line.code==='K1'&&st.layout==='twin'))
    layDeck(b,st,aprons,a,z,lo,hi)
  if(!hub&&!labels.korail&&!university)for(const x of [lo,hi]){
    const s=x===lo?-1:1
    b.sweep('cement',a,z,[[x-s*.18,-.42],[x-s*.18,.92],[x,.92],[x,-1.32]],0xb1afa9,1.78)
    b.sweep('steel',a,z,[[x,1.02],[x,1.064],[x-s*.096,1.064]],0x777d7e)
  }
  if(b.course.line.code==='Kd'&&(st.stop.code==='K210'||st.stop.code==='K261'))
    darkSlabs(b,st,aprons,a,z,f,st.stop.code==='K210'?0x55585b:0x6b6d6f,st.stop.code==='K210'?3.6:4.8)
  if(viaductHouse(b.course.line.code,st.stop.code))viaductStorey(b,st,lo,hi,a,z,f,labels)
  const storey=metroStorey(b.course.line.code,st.stop.code)
  if(storey)buildMetroStorey(b,st,storey,lo,hi,a,z)
  if(university)konkukRoof(b,a,z,gap)
  else if(hanyang)hanyangPlatform(b,st,a,z,lo,hi,aprons)
  else if(own){
    const crossed=hasCrossing(b.course.line.code,st.stop.code)
    canopies(b,st,aprons,a,z,f,access,!walkOut&&!belowConcourse(st)||crossed&&st.stop.code==='K119',labels.upright)
    if(crossed)stationCrossing(b,st,lo,hi,a,z,hall,access,f)
    else if(!walkOut&&!belowConcourse(st)){
      // Somebody on foot can go up into most of the buildings over the tracks.
      const span=bridgeSpan(b.course,st,lo,hi),upper=planDeckHall(b,st,aprons,...span)
      if(upper)deckShell(b,st,...span,upper,fascia)
      overpass(b,hall,...span,fascia,false,hallLook(b.course,st),upper)
    }
    stationHouses(b,st,labels)
    neighbours(b,st,f)
    hallWings(b,st,lo,hi)
    if(pungsan(b.course,st))stoneWalls(b,st,lo,hi)
  }
  else if(light)uLineRoof(b,st,lo,hi,a,z,st.edge,common.beam??0x9aafbe,common.ceiling??0xa2a6a5)
  else if(hannam)hannamShed(b,st,aprons,a,z,f,common.beam??0x8e949c,common.ceiling??0x575250)
  else if(gyeongwon)gyeongwonHall(b,st,aprons,labels,f)
  else if(sinchon)sinchonStation(b,st,aprons,a,z,f,access)
  else if(gyeonggang)gyeonggangStation(b,st,aprons,labels,a,z,f)
  else if(bosan){
    bosanShed(b,st,lo,hi,a,z,f)
    underStation(b,st,aprons,labels.pole,labels.roofName,labels.line1Entrance)
  }
  else if(galmae)curvedCanopy(b,a,z,lo+.83,hi-.83,5.95,2.68,common.beam??0x63726f,'ridge',lift(common.ceiling??0x736660))
  else if(gwanggyo){
    glazedShed(b,hall+6.81,z,lo,hi,common.beam??0xbabbb9,common.ceiling??0xbcbcb9)
    gwanggyoWalls(b,hall+6.81,z,lo,hi,f,common.beam??0xbabbb9)
    gwanggyoHouse(b,hall,lo,hi,labels)
  }
  else if(dome)suinStation(b,st,aprons,labels,a,z,lo,hi,f,dome)
  else if(seongsu)greenShed(b,st,lo,hi,f)
  else if(cover){
    const deck=(dir:number)=>platformDetails(b.course.line.code,st.stop.code,dir).ceiling??common.ceiling
    const ceilings=st.siding?[common.ceiling,common.ceiling] as const:[deck(b.course.dir),deck(-b.course.dir)] as const
    const upper=planDeckHall(b,st,aprons,lo,hi),reach=deckReach(b.course,st)
    if(upper&&reach){
      // Surisan. The roof stops at both ends of the building over the tracks.
      const u=st.d+reach[0],v=st.d+reach[1]
      buildLineShed(b,cover,aprons,lo,hi,a,u,f,ceilings);buildLineShed(b,cover,aprons,lo,hi,v,z,f,ceilings)
      shedUnderDeck(b,cover,aprons,lo,hi,u,v,f,6.46)
      deckShell(b,st,lo,hi,upper,fascia)
      overpass(b,hall,lo,hi,fascia,false,hallLook(b.course,st),upper)
    }else buildLineShed(b,cover,aprons,lo,hi,a,z,f,ceilings)
  }else if(arch){
    const rib=common.beam??0x275b49
    curvedCanopy(b,a,z,lo-.74,hi+.74,5.95,2.68,rib,true)
    for(const x of [lo,hi]){
      for(let d=a;d<=z;d+=6.24)b.box('paint',d,x,2.77,.267,6.88,.243,rib)
      b.sweep('glass',a,z,[[x,1.27],[x,5.94]],0x9dc7b1)
    }
  }else if(local)suinHalls(b,st,labels,a,z,f,lo,hi,aprons)
  else if(noryangjin)noryangjinStation(b,st,aprons,f,labels)
  else if(hub)yongsan(b,st,labels,gap/2,f)
  else if(deckHall(b.course,st))deckStation(b,st,aprons,a,z,lo,hi)
  else if(cheonmasan)stationCrossing(b,st,lo,hi,a,z,hall,access,f)
  else if(sindap)footbridge(b,st.d+6.6,wellCentres(b.course,st,aprons),f,7.62)
  else if(!walkOut&&!belowConcourse(st)&&!levelGates(b.course,st)){
    const upper=planDeckHall(b,st,aprons,lo,hi)
    if(upper)deckShell(b,st,lo,hi,upper,fascia)
    overpass(b,hall,lo,hi,fascia,false,undefined,upper)
  }
  // Sinnae, Cheonmasan and the stations north of Munsan have their own
  // building without a roof of their own on the platforms.
  if(!own)stationHouses(b,st,labels)
  if(own?.hung)canopyWires(b,st)
  else catenary(b,st,lo,hi,hub,arch&&!own,dome)
  stationFront(b,st,lo,hi)
}

// Sindap, Sinseol-dong side only. The stone edging follows the outer
// platform, with the planted terrace behind the passenger aisle.
function sindapGarden(b:Batch,st:Platform,x:number,s:number,f:number,house?:{d:number,half:number}){
  const rng=random(2112)
  for(const k of [-1,1]){
    const d=st.d+k*b.course.dir*27
    // The bed ends at the wall of the station building.
    let u=d-16,v=d+16
    if(house&&u<house.d+house.half&&v>house.d-house.half){
      if(d>house.d)u=house.d+house.half+.1
      else v=house.d-house.half-.1
    }
    b.sweep('stone',u,v,[[x,f-.31],[x,f+.13],[x+s*1.3,f+.13],[x+s*1.3,-.9]],0x88755f)
    for(let j=-19;j<=19;j++){
      const at=d+j*.82*b.course.dir
      if(at<u+.4||at>v-.4)continue
      b.box('granite',at,x+s*.19,f+.165,.39,.28+.06*(j%3),.79,0x8c8781,.09*(j%2),.057*(j%3))
      if(!b.kit.has('Seoul foliage'))continue
      const q=x+s*(j%4===0?.59:.48),p=b.coord(at,q,f+.16)
      if(j%4===0){
        b.pole('base',at,q,f+1.22,.086,2.26,0x5a4737)
        for(const t of [-1,1])b.rod('base',b.coord(at,q,f+1.3),b.coord(at+t*.53,q,f+2.25),.039,0x615041)
        tree(b,p.x,p.y,p.z,3.98,rng,1.92)
      }else tree(b,p.x,p.y,p.z,1.32,rng,1.27,true)
    }
  }
}

// Openings in the platforms where the flight down is drawn below them.
export function stairWells(c:Course,st:Platform){
  if(sangbong(c.line.code,st.stop.code))return sangbongWells(c,st).sort((p,q)=>p.d-q.d)
  // Konkuk Univ., Dangsan and the sheds of Line 2 lay their own slabs.
  if(konkuk(c,st)||c.line.code==='K2'&&st.stop.code==='237'||elevated(c,st))return []
  const {inner,outer}=stairwell(c,st)
  return belowConcourse(st)?[{d:platformAccess(c,st),half:(inner+outer)/2}]:[]
}

/** Lateral centre of the opening down to the concourse. On the U Line it lies
 * against the outer wall and leaves one broad passage beside the doors
 * (photographs 29353, 29355, 29351 and 43862). */
export function wellCentre(c:Course,st:Platform,left:number,right:number){
  const mid=(left+right)/2
  if(!uLineHall(c.line.code,st.stop.code)){
    // An escalator beside the steps widens the opening towards the wall.
    const {inner,outer}=stairwell(c,st)
    return mid+Math.sign(mid-gapAt(c,st.d)/2)*(outer-inner)/2
  }
  return mid>gapAt(c,st.d)/2?right-1.62:left+1.62
}

/** Centres of the openings of all platforms, in order across the line. */
export const wellCentres=(c:Course,st:Platform,aprons:readonly {left:number,right:number}[])=>
  aprons.map(p=>wellCentre(c,st,p.left,p.right)).sort((p,q)=>p-q)
/** Structural deck under the platforms and the tracks, open for the steps. */
export function layDeck(b:Batch,st:Platform,aprons:readonly {left:number,right:number}[],a:number,z:number,lo:number,hi:number,color=0x767771){
  pierce(a,z,lo,hi,stairWells(b.course,st),wellCentres(b.course,st,aprons),
    (u,v,l,r)=>b.sweep('cement',u,v,[[l,-1.36],[l,-.42],[r,-.42],[r,-1.36]],color,2.2))
}

// Clear panes between flat steel posts under one thick polished rail.
function glassWell(b:Batch,d:number,x:number,f:number,labels:Signs,roof:number,out:number){
  const inner=x-out*1.09,wall=x+out*1.09
  underpassSteps(b,d,x,f)
  b.box('bumps',d-7.32,x,f+.013,2.18,.025,.4)
  for(const q of [inner,wall])b.box('granite',d,q,f+.05,.16,.1,14.1,0xb6b7b6)
  b.box('glass',d,inner,f+.56,.02,.78,13.9,0xb9cfca)
  b.box('glass',d+7,x,f+.56,2.18,.78,.02,0xb9cfca)
  // Brownish posts, clear panes and a frosted green one in every third bay
  // (29345, 29349, 29353).
  for(let i=0;i<=10;i++){
    const u=d+(i/5-1)*7
    b.box('steel',u,inner,f+.56,.09,.94,.03,0x9a7d66)
    if(i<10&&i%3===0)b.box('base',u+.7,inner,f+.56,.026,.78,.92,0xb9d2c1)
  }
  for(const o of [0,1.09,2.18])b.box('steel',d+7,inner+out*o,f+.56,.03,.94,.09,0x9a7d66)
  b.pipe('chrome',d-7.25,d+7,inner,f+1.05,.045,0xdfe2e3)
  b.rod('chrome',b.coord(d+7,inner,f+1.05),b.coord(d+7,wall,f+1.05),.09,0xdfe2e3)
  // Handrails run down both sides of the flight.
  for(const q of [inner+out*.1,wall-out*.1])
    b.rod('chrome',b.coord(d-7,q,f+.86),b.coord(d-1.25,q,f-1.95),.05,0xd3d7d8)
  for(const o of [-.8,.8])b.box('steel',d-7.15,x+o,(roof+f+2.39)/2,.047,roof-f-2.39,.044,0x34383c)
  b.box('rubber',d-7.15,x,f+2.39,2.35,.57,.19,0x141e26)
  b.face(labels.exit,d-7.25,x,f+2.39,2.28,.535,0)
}

export function stairs(b:Batch,st:Platform,x:number,f:number,labels:Signs,hub:boolean,roof:number,d:number){
  if(uLineHall(b.course.line.code,st.stop.code)&&belowConcourse(st)){
    const hall=stationHall(st)
    if(hall){
      underpassEnd(b,d,x,f,true)
      b.box('granite',d+7.08,x,hall.y-.066,2.2,.132,.24,0xb7b7b2)
    }
    return glassWell(b,d,x,f,labels,roof,x>gapAt(b.course,st.d)/2?1:-1)
  }
  if(belowConcourse(st)){
    const maglev=maglevStop(b.course,st)
    if(maglev)maglevSteps(b,d,x,f)
    else underpassSteps(b,d,x,f)
    // Somebody on foot goes on through a door into the hall (bridge-hall.ts).
    const hall=!!stationHall(st)?.doors
    underpassEnd(b,d,x,f,hall||st.stop.name==='성수')
    if(hall)b.box('granite',d+7.08,x,stationHall(st)!.y-.066,2.2,.132,.24,0xb7b7b2)
    b.box('bumps',d-(maglev?8.72:7.32),x,f+.013,2.18,.025,.4)
    const screen=screened(b.course.line.code,st.stop.code)
    if(screen)wellScreen(b,d,x,f)
    for(const s of [-1,1]){
      if(screen){b.box('steel',d-7.15,x+s*.8,(roof+f+2.39)/2,.047,roof-f-2.39,.044,0x777f89);continue}
      const q=x+s*1.09
      b.box('granite',d,q,f+.168,.14,.336,14.1,0xb6b7b6)
      for(const h of [.69,1.03])b.pipe('steel',d-7,d+7,q,f+h,.034,0xd9dfe1)
      for(let i=-7;i<=7;i++)b.pole('steel',d+i,q,f+.677,.029,.73,0xcbcdcd)
      b.box('steel',d-7.15,x+s*.8,(roof+f+2.39)/2,.047,roof-f-2.39,.044,0x777f89)
    }
    b.box('rubber',d-7.15,x,f+2.39,2.35,.57,.19,0x141e26)
    b.face(labels.exit,d-7.25,x,f+2.39,2.28,.535,0)
    if(!screen)b.box('steel',d+7,x,f+.54,2.24,1.08,.116,0xb5bbbd)
    return
  }
  const gwanggyo=b.course.line.code==='Kg'&&st.stop.code==='D19'
  // The passages of the airport railway stand still for both directions.
  const climb=gwanggyo||arexSurface(b.course,st)&&b.course.dir<0?-1:1
  const base=(gwanggyo?d:st.d)-climb*7.8,top=hub?8.2:7.62,w=2.14
  const n=Math.ceil((top-f)/.163),pitch=14.4/n
  // Goksan, Unjeong and Cheongnyangni have a pair of escalators instead
  // (5774, 20626, 42003).
  const pair=escalatorPair(b.course.line.code,st.stop.code)
  if(pair!==undefined)return escalators(b,x,f,labels.exit,roof,base,top,climb,pair)
  for(let j=0;j<n;j++){
    const d=base+climb*j*pitch,h=(j+1)*(top-f)/n
    b.box('cement',d,x,f+h/2,w,h,pitch+.006,0x959491)
    b.box('steel',d-climb*pitch*.41,x,f+h,w,.018,.057,0xcdc9bf)
    if(!(j%6))b.box('paint',d-climb*pitch*.23,x,f+h+.01,w,.018,.032,0xe1a440)
  }
  for(const o of [-1,1]){
    const xx=x+o*w*.5
    for(const h of [.28,.96])b.rod('steel',b.coord(base,xx,f+h),b.coord(base+climb*14.4,xx,top+h),.038,0xc7c9c5)
    for(let i=0;i<12;i++){
      const q=i/12
      b.box('steel',base+climb*14.4*q,xx,f+.53+q*(top-f),.054,.87,.051,0x818787)
    }
    b.box('steel',base-climb*.67,x+o*.8,(roof+f+2.41)/2,.048,roof-f-2.41,.048,0x899393)
  }
  b.box('base',base-climb*.67,x,f+2.41,2.35,.601,.174,0x162434)
  b.face(labels.exit,base-climb*.77,x,f+2.41,2.29,.55,climb===1?0:PI)
  b.box('bumps',base-climb*1.1,x,f+.011,w,.024,.33)
}

export function overpass(b:Batch,d:number,left:number,right:number,fascia:number,inset:boolean,look?:HallLook,upper?:Hall){
  const hollow=!!upper
  const x=(left+right)/2,span=right-left+(inset?0:2.6)
  if(look?.vault)hallVault(b,d,x,span+.6,look.vault)
  const gable=look?.gable
  if(look&&gable){
    // It stands at the ends of the hollow building, clear of the hall.
    const ends=upper&&[upper.a-.5,Math.max(upper.z+2.1,d)]
    if(ends)hallGable(b,(ends[0]+ends[1])/2,x,{...look,gable},(ends[1]-ends[0])/2+.59)
    else hallGable(b,d,x,{...look,gable})
  }
  if(!hollow){
    b.box('cement',d,x,7.04,span,1.16,14.2,0x8b8984)
    b.box('base',d,x,9.69,span-.44,4.33,13.62,look?.wall??0x9c9fa1)
  }
  b.box('paint',d,x,11.93,span+.64,.36,14.85,look?.trim??fascia)
  for(const q of look?.vault||gable?[]:[-.36,.36]){
    const vent=x+q*span
    b.box('base',d,vent,12.72,2.52,1.24,4.67,0xbec0bb)
    for(let j=0;j<5;j++)b.box('steel',d,vent,12.34+j*.172,2.17,.113,4.77,0x626c70)
  }
  for(let j=-3;j<=3;j++){
    const at=d+j*2.19
    // The beams stop at the openings of the stairs.
    const cuts=upper&&at>upper.well[0]-.2&&at<upper.well[1]+.2?hallHoles(upper):[]
    let from=x-span/2
    for(const [l,r] of [...cuts,[x+span/2,x+span/2] as const]){
      b.box('base',at,(from+l)/2,6.32,l-from,.29,.184,0x5f6662)
      b.box('steel',at,(from+l)/2,6.172,l-from,.065,.33,0x848e90)
      from=r
    }
  }
  for(const s of [-1,1]){
    const end=d+s*6.85
    if(!hollow)b.box('steel',end,x,9.54,span-.65,2.5,.09,(gable?look?.wall:look?.glass)??0x436072)
    if(!hollow){
      b.box('paint',end,x,8.45,span-.43,.19,.2,0xc6c7c3)
      b.box('steel',end,x,10.13,span-.65,.066,.17,0xa7abab)
    }
    const n=hollow?0:Math.floor(span/1.52)
    for(let j=0;j<n;j++){
      b.box('base',end,x+(j-(n-1)/2)*1.52,9.52,.092,2.56,.16,look?.frame??0xbac0c1)
    }
    const col=x+s*(span*.5-.6)
    for(let j=-1;j<=1;j++)b.pole('steel',d+j*1.1,col+.58*s,5.61,.111,12.31,0x828987)
    for(const t of [-1,1])b.box('cement',d+t*4.61,col,2.1,.77,9.84,.74,0xbab7b0)
    b.box('base',d,col,8.82,1.58,5.04,14,look?.wall??0xbabaaf)
  }
}

// Underside of each floor above the tracks, including the higher
// ceiling above the south stair landings.
function yongsanCeiling(t:number){
  if(t< -98.5)return 7.105
  if(t<=98.5)return 6.74
  if(t<=106.5)return 7.065
  return t<117?10.9:7.08
}

// Yongsan station building 210309806 and islands 458500958/9, 428895606.
// The ends of the long-distance platforms continue past the headhouse.
// Their widths follow the tracks, which converge outside the station.
function yongsanApproaches(b:Batch,st:Platform,origin:number,labels:Signs,split:boolean){
  const c=b.course,dir=c.dir,at=(t:number)=>st.d+t*dir
  const express=c.track.han?.road==='express'
  const rows=new Map<number,number[]>()
  const island=(off:number,t:number)=>{
    if(!c.track.han)return {q:off===-32?gapAt(c,at(t))/2:origin+off*dir,w:8.62}
    let row=rows.get(t)
    if(!row){
      const d=at(t),layout=hanLayout(c,d)!
      // Last two siding slots are the Noryangjin throat, not Yongsan.
      row=[...layout.positions,...hanSiding(c,d).slice(0,-2)].sort((a,b)=>(a-b)*dir)
      rows.set(t,row)
    }
    // On Line 1 the two shared platforms and the single face of 6
    // sit one track farther west than the old paired road sections.
    const i=(off+32)/8+(split&&off<=0?1:0)+(express?2:0)
    return {q:(row[i]+row[i+1])/2,w:Math.abs(row[i]-row[i+1])-3.38}
  }
  // Project the ends of ways 624089661/2, 458500959/8 and 428895606
  // along the southbound track. The intermediate island at +48 m
  // shares its neighbour's estimated limits. Kc has a shorter static yard.
  const ends=c.track.han?[[-32,173.7,174.5],[-16,174.8,174.8],[16,178.2,242.2],
    [32,217.1,205.1],[48,217.1,205.1],[64,216.9,211.2]]:
    [16,32,48,64].map(off=>[off,135,135])
  for(const [off,north,south] of ends)for(const s of [-1,1]){
    if(express&&off===64)continue
    const end=s<0?north:south,from=at(s*103.5),to=at(s*end)
    const a=Math.min(from,to),z=Math.max(from,to)
    const h=off<0?c.line.train.floor-.026:.58
    const axis=(d:number)=>island(off,(d-st.d)*dir).q
    const width=(d:number)=>island(off,(d-st.d)*dir).w
    // Both edges follow the changing track spacing. Separate rigid slabs
    // leave transverse cracks where an outer road starts to curve.
    b.sweep('cement',a,z,[[-.5,-.72],[-.5,h],[.5,h],[.5,-.72]],0xb0b1aa,2,2,axis,undefined,false,width)
    b.sweep('base',a,z,[[-.5,h+.004],[0,h+.004,1.08],[.5,h+.004]],0xcecaba,2,2,axis,undefined,false,width)
    for(const k of [-1,1]){
      const edge=(d:number)=>axis(d)+k*(width(d)/2-.27)
      b.sweep('paint',a,z,[[-.12,h+.015],[.12,h+.015]],0xebbd47,1,2,edge)
      b.sweep('base',a,z,[[k*.27,h-.23],[k*.27,h],[k*.06,h]],0xbebcb6,1,2,edge)
    }
    b.box('cement',to,axis(to),(h-.72)/2,width(to),h+.72,.09,0x959796)
    if(off<0)continue
    // Blue service cabinets set back from the platform edge.
    const t=s*(end-5),{q}=island(off,t)
    b.box('base',at(t),q,1.63,1.12,2.1,.81,0x1c507c)
    for(const h of [.85,2.45])b.box('steel',at(t),q,h,1.13,.064,.84,0x848a8b)
  }
  // The enclosed concourse opens onto paired stairs under the south parking deck.
  const center=origin+dir*4,steel=0xd8dcd9
  b.box('base',at(102),center,7.63,112,1.13,9,0xbfbfba)
  b.box('steel',at(102),center,10.09,111.94,3.83,8.94,0x458082)
  for(let i=-35;i<=35;i++)b.box('base',at(106.51),center+i*1.59,10.07,.099,3.78,.137,steel)
  for(const h of [8.44,10.92,11.92])b.box('steel',at(106.58),center,h,112,.12,.136,steel)
  // In the rear cab view (11Lu96qJOYE) the stairs and escalator stand
  // side by side on the two islands bordering the departure road.
  for(const off of [16,32,48]){
    const foot=124.3,top=106.5
    const side=off===32?-dir:dir
    const stair=(t:number)=>island(off,t).q-side*.88
    const escalator=(t:number)=>island(off,t).q+side*1.82
    for(let i=0;i<43;i++){
      const t=foot-(foot-top)*(i+.5)/43
      const h=.59+(8.18-.59)*(i+1)/43
      b.box('base',at(t),stair(t),h-.245,3.55,.49,.438,0xa6a6a2)
      b.box('steel',at(t+.206),stair(t),h-.013,3.55,.028,.036,0xcdcfc9)
      b.box('rubber',at(t),escalator(t),h-.19,1.13,.38,.428,0x363739)
      b.box('steel',at(t+.192),escalator(t),h,1.1,.026,.039,0x83837f)
    }
    for(const k of [-1,1]){
      const lo=stair(foot)+k*1.76,hi=stair(top)+k*1.76
      const x=escalator(foot)+k*.64,y=escalator(top)+k*.64
      b.rod('steel',b.coord(at(foot),x,.86),b.coord(at(top),y,8.45),.58,0x8f9495,.144)
      b.rod('rubber',b.coord(at(foot),x,1.56),b.coord(at(top),y,9.15),.067,0x1c2023)
      b.pole('steel',at(foot),x,1.07,.079,.98,0xa0a6a7)
      for(const h of [-.41,.35,.94]){
        const start=b.coord(at(foot),lo,.59+h),end=b.coord(at(top),hi,8.18+h)
        b.rod(h>0?'steel':'base',start,end,h>.9?.061:.331,h>.9?0x20262d:0xb7bab6,h>.9?0:.137)
      }
      b.pole('steel',at(foot),lo,1.09,.06,.94,0xb8bfbc)
    }
    const q=stair(foot)
    b.box('base',at(foot),q,3.17,3.63,.72,.16,0xdba638)
    b.face(labels.exit,at(foot+.092),q,3.17,3.35,.708,dir>0?PI:0)
    for(const k of [-1,1])b.pole('steel',at(foot),q+k*1.76,5.29,.033,3.63,0x828b8d)
  }
  // OSM 210309806 ends at +177.7 / +177.9 m. The last 80 m are part
  // of I'Park Mall itself. Widen the footprint slightly for the game's
  // track fan and shorten it for the static Gyeongui–Jungang yard.
  // KORAIL vVKWyFbRGKY 1:06:16, rear view 11Lu96qJOYE 4:22.
  const end=c.track.han?177.8:134
  const span=119.5,mid=origin+dir*16,wall=0xe1e4e0
  const front=at(end)
  yongsanRoof(b,st.d,mid,end)
  // Keep a full storey of headroom above the top of the escalators.
  b.box('cement',at((117+end)/2),mid,7.58,span,1,end-117,0x888987)
  // Set the mass behind a common facade plane on the curving approach.
  b.box('base',at((98+end)/2),mid,15.86,span,9.92,end-99.2,0x999b99)
  b.box('base',at((79+end)/2),mid,26.63,span+.6,11.68,end-80.2,wall)
  b.box('base',at(end-.5),mid,26.63,span+.6,11.68,1,wall)
  for(const k of [-1,1]){
    b.box('base',at((98+end)/2),mid+k*(span/2-.27),9.49,.54,2.84,end-98,0x888b89)
    // Cross-braced parking bays seen from the west car park and
    // Hangang-daero 23-gil (Kakao road views 1184160413 / 1212767609).
    const side=mid+dir*k*(span/2+.22),d=at((98+end)/2)
    const count=Math.round((end-98)/4.2),pitch=(end-98)/count
    for(let j=0;j<4;j++){
      const y=7.82+j*3.44
      b.box('base',d,side,y,.95,1.46,end-98,0xc4c9c4)
      b.box('base',d,side,y+1.72,.45,1.99,end-98,0x4e5053)
      for(let i=0;i<count;i++){
        const t=98+(i+.5)*pitch,x=side+dir*k*.34
        b.box('paint',at(t),x,y+1.72,.22,2.01,.37,0x9f7770)
        for(const s of [-1,1]){
          b.rod('base',b.coord(at(t-s*pitch/2),x,y+.73),b.coord(at(t+s*pitch/2),x,y+2.71),.13,wall,.23)
        }
      }
    }
    b.box('steel',at(end-18),side+dir*k*.26,24,.51,1.49,23.5,0x424f56)
    for(let j=0;j<11;j++)b.box('base',at(end-8-j*2),side+dir*k*.52,24,.12,1.48,.095,0x85898b)
  }
  // Four open parking levels with recessed dark bays, pale parapets
  // and a white ventilated upper wall above the tracks.
  for(let level=0;level<4;level++){
    const y=7.82+level*3.44
    b.box('base',front,mid,y,span,1.48,.88,0xcdd0cd)
    b.box('base',front,mid,y-.69,span,.13,1.07,0x868986)
    b.box('base',front,mid,y+1.72,span-.16,1.96,.12,0x575955)
    if(level>0)b.box('base',at(end+.45),mid-dir*14,y,32,1.48,1.22,0xd3d6d2)
    for(let j=-32;j<=32;j++){
      b.box('steel',at(end+.19),mid+j*1.84,y+1.72,.075,1.97,.22,0xb0b2ae)
    }
    for(const off of [-48,-30,-14,2,18,34,50]){
      const x=mid+dir*off
      b.box('base',at(end+.09),x,y+1.72,.42,1.97,.13,0x8f7d79)
      for(const k of [-1,1]){
        const d=at(end+.1)
        b.rod('base',b.coord(d,x,y+.82),b.coord(d,x+k*2.24,y+2.68),.095,0x978b88,.09)
      }
    }
  }
  b.box('base',front,mid,20.95,span+.66,.54,1.43,0x969996)
  b.box('base',front,mid,32.41,span+.78,.32,.98,0xbfc3c0)
  for(const [off,w,h] of [[-55,5.3,6.1],[-46,5.3,6.1],[-38,4.4,4.2],[-30,4.4,4.2],
    [-8,4.7,4.2],[0,4.7,4.2],[16,19.5,4.2],[34,5.3,6.1],[43,5.3,6.1]]){
    const x=mid+dir*off
    b.box('base',front,x,23.43+h/2,w,h,.24,0x596164)
    for(let i=1;i<h/.44;i++)b.box('steel',at(end+.14),x,23.43+i*.44,w,.065,.08,0x868e8d)
    for(let u=1.86;u<w-.6;u+=1.86)b.box('base',at(end+.19),x-w/2+u,23.43+h/2,.074,h,.08,0x939b99)
  }
  // Y-shaped supports follow each island as the tracks fan apart.
  const bays=c.track.han?5:2
  for(let i=1;i<=bays;i++){
    const t=98+(end-99)*i/bays,d=at(t)
    const top=yongsanCeiling(t)
    b.box('cement',d,mid,top-.18,span-.1,.4,.89,0x878c8d)
    for(const off of [-32,-16,0,16,32,48,64]){
      if(express&&off===64)continue
      if(off>=16&&off<=48&&t<=125)continue
      const {q}=island(off,t)
      // The two clad piers on the intercity side continue up through
      // the first three parking levels.
      if(i===bays&&(off===16||off===32)){
        b.box('base',front,q,8.37,3.43,17.84,2.42,0xbcbeba)
        for(let j=1;j<16;j++)b.box('base',at(end+1.21),q,j*1.08,3.42,.044,.07,0x939695)
        continue
      }
      b.box('cement',d,q,(top-.56)/2,1.09,top+.56,1.16,0xc2c4c0)
      for(const k of [-1,1]){
        b.rod('base',b.coord(d,q,top-2.37),b.coord(d,q+k*2.56,top-.22),.232,0xbcc0be,.423)
      }
    }
  }
  // North parking deck and the slotted parapet facing Namyeong.
  const n=c.track.han?174:134
  const length=n-97,deck=at(-(97+n)/2)
  const q=origin+dir*10
  for(const h of [7.57,11.04]){
    b.box('cement',deck,q,h,119.5,.93,length,0xbabcb9)
    b.box('base',at(-n),q,h+.66,119.6,.91,.37,0xcdd0cc)
    b.box('steel',at(-n),q,h+1.26,119.6,.056,.23,0x878b89)
    for(let i=-32;i<=32;i++)b.box('steel',at(-n),q+1.85*i,h+1.17,.061,.27,.13,0x878b89)
  }
  for(let i=1;i<=4;i++){
    const t=-97-length*i/4,d=at(t+.96)
    for(const off of [-32,-16,16,32,48,64]){
      if(express&&off===64)continue
      const {q}=island(off,t+.96)
      b.pole('cement',d,q,5.16,.495,11.43,0xc9c7bd)
      if(off>0)b.pole('paint',d,q,2.24,.499,.174,0xb04132)
      for(const k of [-1,1])b.rod('base',b.coord(d,q,4.91),b.coord(d,q+k*2.18,7.25),.188,0xc7cac6,.383)
    }
    b.box('cement',d,q,6.97,119.4,.37,1.21,0x888d8d)
  }
}

function yongsan(b:Batch,st:Platform,labels:Signs,origin:number,f:number){
  // Left to right on the Namyeong approach: Gyeongui–Jungang,
  // commuter/express platforms, then the intercity and high-speed islands.
  const dir=b.course.dir,mid=st.d
  const jungang=b.course.line.code.startsWith('Kc')
  const split=!!b.course.track.han&&b.course.track.han.road!=='main'
  const express=b.course.track.han?.road==='express'
  // Keep the intercity islands and the mall in the same place whether
  // the player is using the local pair or the Gyeongin express pair.
  if(split)origin=hanLayout(b.course,mid)!.positions[4]-10*dir
  if(jungang)origin+=32*dir
  const x=origin+dir*12,span=166
  // Keep facade spandrels coplanar. The railway curves through the building.
  const frame=b.frame(mid)
  const shell=(key:string,d:number,q:number,h:number,w:number,height:number,l:number,color:number)=>{
    const p=b.coord(mid,q,h)
    b.block(key,p.x+(d-mid)*frame.dx,p.y,p.z+(d-mid)*frame.dz,w,height,l,color,frame.yaw)
  }
  if(jungang)stationYard(b,st,origin)
  yongsanApproaches(b,st,origin,labels,split)
  b.sweep('stone',mid-108,mid+108,[[x-85,-.55,.45],[x+85,-.55,.45]],0x675f55,1.5)
  shell('base',mid,x,7.48,span,1.48,197,0x666865)
  shell('base',mid,x,14.39,span-1,12.55,195,0xb7b9b8)
  shell('base',mid,x,31.53,span-4,22.08,159,0xd5d4d0)
  for(let n=-6;n<=6;n++){
    const d=mid+n*15
    shell('base',d,x,6.42,span,.74,1.04,0x494a4a)
    shell('steel',d,x,5.99,span,.17,1.26,0x4e5255)
    shell('base',d+7.5,x,6.36,span,.69,.54,0x545556)
    for(const k of [-1,1]){
      const tray=origin+k*3.06
      b.box('steel',d,tray,5.51,.65,.103,.082,0x858689)
      b.box('steel',d,tray,(6.05+5.51)*.5,.059,.54,.083,0x878584)
      b.box('base',d,tray,4.87,.82,.19,1.36,0x71716e)
      b.box('lamp',d,tray,4.76,.63,.048,1.19,0xd8ebff)
    }
  }
  for(const k of [-1,1]){
    for(let j=0;j<4;j++){
      const q=origin+k*(2.82+j*.135)
      b.sweep('steel',mid-96,mid+96,[[q-.054,5.61],[q,5.553],[q+.054,5.61],[q,5.67]],j===0?0x755649:0x696a6e)
    }
  }
  // The station builder supplies 2/3, 4/5 and 6 on Line 1. Only the
  // outside Gyeongui–Jungang face and the mainline islands remain.
  const secondary=express?[-52,16,32,48]:split?[-44,16,32,48,64]:[jungang?0:-32,-16,16,32,48,64]
  for(const off of secondary){
    const q=origin+off*dir
    const commuter=off<=0
    const w=commuter?8.4:8.62
    const height=commuter?f:.58
    const l=q-w/2,r=q+w/2
    b.sweep('cement',mid-103.5,mid+103.5,[[l,-.72,.5],[l,height],[r,height],[r,-.72,.5]],0x8f918e,2.51)
    b.sweep('granite',mid-103.5,mid+103.5,[[l,height+.004],[q,height+.004,1.18],[r,height+.004]],0xc8cbcb,2)
    b.sweep('base',mid-102,mid+102,[[l-.22,5.09],[l-.22,4.73],[r+.22,4.73],[r+.22,5.09]],0x757677)
    for(const s of [-1,1]){
      b.box('cement',mid+s*103.5,q,(height-.72)/2,w,height+.72,.26,0x959796)
      b.box('base',mid+s*102,q,4.91,w+.44,.36,.16,0x757677)
      if(!commuter)continue
      const tip=mid+s*103.24
      for(let i=-4;i<=4;i++)b.box('steel',tip,q+i*(w-.24)/8,height+.61,.058,1.22,.058,0x999da0)
      for(const y of [.22,.64,1.19])b.box('steel',tip,q,height+y,w-.22,.045,.046,0xa7a9aa)
      b.box('base',tip-s*1.2,q,height+1,.86,2,.69,0x888e8f)
      for(let j=0;j<6;j++)b.box('steel',tip-s*.84,q,height+.52+j*.074,.64,.036,.05,0x494e51)
      const access=mid+s*63
      b.box('base',access,q,2.67,2.72,4.31,6.3,0x888c8c)
      for(const k of [-1,1]){
        b.box('steel',access,q+k*1.375,height+1.64,.069,1.26,4.93,0x31465a)
        for(const j of [-1,0,1])b.box('paint',access+j*1.43,q+k*1.42,height+1.64,.044,1.32,.068,0xa8adaf)
      }
    }
    for(const k of [-1,1]){
      const edge=q+k*(w*.5-.27)
      const lamp=edge-k*.63
      if(split&&commuter&&k!==dir){
        for(const h of [.58,1.19])b.sweep('steel',mid-103,mid+103,[[edge,height+h],[edge,height+h+.056]],0x9da2a4)
        for(let i=-51;i<=51;i++)b.box('steel',mid+i*2,edge,height+.6,.059,1.2,.059,0x9da2a4)
        continue
      }
      b.sweep('paint',mid-103,mid+103,[[edge-.12,height+.015],[edge+.12,height+.015]],0xebbd47)
      b.sweep('lamp',mid-101,mid+101,[[lamp-.066,4.71],[lamp+.066,4.71]],0xdde9ff)
      if(commuter){
        const a=mid-101.5,z=mid+101.5
        b.sweep('glass',a,z,[[edge,f+.14],[edge,f+2.23]],0x8ca2a7)
        b.sweep('base',a,z,[[edge-.1,f+2.9],[edge-.1,f+2.21],[edge+.1,f+2.21],[edge+.1,f+2.9]],0xb4babd)
        b.sweep('paint',a,z,[[edge+k*.11,f+2.27],[edge+k*.11,f+2.31]],off<=-32?0x76bdae:0x194881)
        for(const y of [f+.095,f+2.18])b.sweep('rubber',a,z,[[edge,y-.047],[edge,y+.047]],0x26292b)
        for(let j=-60;j<=60;j++){
          const d=mid+j*1.69
          b.box('base',d,edge,f+1.12,.14,2.25,.097,0x8f9498)
          b.box('rubber',d+.058,edge,f+1.12,.057,2.16,.024,0x282d30)
          if(!split&&!(j%4)&&labels.header)b.face(labels.header,d,edge-k*.112,f+2.5,1.98,.33,-k*HALF)
        }
      }
    }
    for(let i=-6;i<=6;i++){
      const d=mid+i*15
      b.pole('base',d,q,3.33,.594,6.66,0xbcbdb9)
      b.pole('steel',d,q,height+.15,.633,.3,0x676c72)
      if(!commuter){
        b.pole('paint',d,q,2.34,.6,.19,0xb13d33)
        b.pole('steel',d,q,2.21,.6,.025,0xa0a3a5)
      }
      b.box('base',d,q,5.81,2.54,.85,1.67,0x747572)
      b.box('steel',d,q,4.72,w+.4,.22,.31,0x707378)
    }
  }
  for(const face of [-1,1]){
    const end=mid+face*dir*97.5
    const side=dir*face
    for(const off of split?[-28,-12,4,...secondary]:[-32,-16,0,16,32,48,64]){
      const q=origin+dir*off
      b.pole('base',end,q,3.31,.54,6.8,0xc5c6bd)
      for(const k of [-1,1]){
        b.rod('base',b.coord(end,q,4.44),b.coord(end,q+k*2.87,6.72),.212,0xc5c6bd,.382)
        b.box('base',end,q+k*2.7,6.63,.94,.23,1.37,0x797d7e)
      }
    }
    for(const y of [9.76,14.56,18.53]){
      shell('steel',end,x,y,span-3,2.62,.51,0x394957)
      shell('paint',end,x,y-1.37,span-1,.47,1.16,0xd1d0c9)
      shell('base',end,x,y+1.37,span-1,.23,1.18,0x848681)
      shell('base',end,x,y+.27,span-3,.091,.67,0x9d9e99)
      for(let j=-44;j<=44;j++)shell('base',end,x+j*1.81,y,.085,2.62,.68,0x8c9193)
    }
    for(let j=-5;j<=5;j++)shell('base',end,x+j*15,14.4,1.06,12.74,1.25,0xacafac)
    const upper=mid+side*79.5
    for(const y of (face<0?[22.78]:[22.78,26.05,29.51])){
      shell('steel',upper,x,y,span-8,1.72,.44,0x59636a)
      shell('base',upper,x,y-.96,span-8,.28,.81,0xdadbd6)
      for(let i=-28;i<=28;i++)shell('base',upper,x+i*2.7,y,.128,1.72,.58,0x959697)
    }
    for(const j of [-68,-31,39,68])shell('base',upper,x+dir*j,31.75,6.48,22.9,2.03,0xc5c7c6)
    shell('base',upper,x,42.65,span-3,.482,1.7,0xbcc1c3)
    for(let i=-26;i<=26;i++)shell('base',upper,x+i*3,36,.038,11.82,.31,0x979a9b)
    if(face<0){
      const wall=upper+side*1.29
      shell('paint',wall,x-dir*32,32.54,24.7,11.6,.95,0xb4b4ae)
      shell('base',wall+side*.52,x-dir*32,32.54,23.21,10.12,.32,0xd4d2ca)
      shell('base',wall,x-dir*26.68,44.32,27.64,4.34,8.1,0xc5c6c4)
      for(const y of [13.7,17.37,20.51,24.77]){
        shell('base',wall,x,y,span-4,.73,3.12,0xc7c8c5)
        shell('steel',wall+side*1.52,x,y+.23,span-4,.08,.21,0x797d7d)
      }
    }else for(const k of [-1,1]){
      const offset=x+dir*(k===1?59:-57)
      shell('base',upper+side*1.3,offset,35.14,18.64,8.31,2.19,0xc1c4c2)
      for(let i=0;i<6;i++)shell('steel',upper+side*2.48,offset,32.4+i*.96,16,.33,.26,0x797f84)
    }
    const sign=mid+side*77.6,q=x+dir*37
    shell('base',sign,q,47.57,26.3,10.19,2.18,0x47494c)
    if(labels.mall)b.face(labels.mall,sign+side*1.9,q,47.57,26.05,10.12,side===1?PI:0)
  }
  // East rotunda and west enclosed link bridge.
  const east=x-dir*87
  b.pole('steel',mid-57*dir,east,18.85,15.86,38.4,0x38556a)
  for(let i=0;i<=9;i++)b.pole('paint',mid-57*dir,east,i*4.23,16.09,.35,0xbebfbc)
  b.pole('base',mid-57*dir,east,38.68,16.4,1.64,0xcdcece)
  b.pole('paint',mid-57*dir,east,32.78,16.23,8.03,0xeaa42d)
  if(labels.store)b.face(labels.store,mid-73.4*dir,east,32.78,14.1,5.62,dir>0?0:PI)
  for(const k of [-1,1]){
    const off=x+k*75
    for(let i=-7;i<=7;i++){
      shell('base',mid+i*10,off,43.61,6.5,2.4,7,0xc1c2bf)
      shell('steel',mid+i*10,off,44.86,6.42,.113,6.93,0x727676)
    }
  }
  const d=mid-dir*67,west=x+dir*97
  b.box('steel',d,west,15.64,34,4.52,6.48,0x354e5f)
  for(const h of [13.33,17.91])b.box('base',d,west,h,34.15,.67,6.76,0xbcbdb7)
  for(let j=-10;j<=10;j++)b.box('base',d,west+1.63*j,15.69,.106,4.66,6.68,0x8c9495)
  // The west service wing descends to the parking apron outside the
  // rail formation. Keep its lower bays clear of the enclosed footbridge.
  const service=origin+dir*87
  const bottom=Math.min(...[-95,0,95].map(t=>{
    const d=mid+dir*t
    return railFoot(b.course,d,service,b.course.surfaceLevel(d)-b.frame(d).y-.8)
  }))
  shell('cement',mid,service,(bottom+6.8)/2,15.7,6.8-bottom,194,0x787d7d)
  for(const y of [3.6,10.2,14.7,18.6]){
    const u=origin+dir*95
    shell('steel',mid+dir*25,u,y,.5,2.21,141,0x394853)
    shell('base',mid+dir*25,u,y-1.23,.93,.32,142,0xaeb3b3)
    for(let i=-20;i<=20;i++)shell('base',mid+dir*(25+i*3.46),u,y,.71,2.27,.12,0x939b9b)
  }
  for(const t of [-61,-20,22,65]){
    const wall=origin+dir*93.1
    shell('base',mid+dir*t,wall,31.53,.98,22.3,2.45,0xbabebc)
    shell('steel',mid+dir*t,wall,28.1,1.12,1.36,22,0x60696c)
  }
  for(const off of [-54,78]){
    for(let i=-5;i<=5;i++){
      const col=origin+dir*off
      b.box('cement',mid+i*17,col,2.7,1.73,8.43,1.63,0x818380)
      b.box('cement',mid+i*17,col,5.82,3.31,.94,2.95,0xa09f9c)
    }
  }
}

// https://commons.wikimedia.org/wiki/File:Bosan_train_station_north.jpg
// https://www.youtube.com/watch?v=qFa0jgVU304 — continuous ridge light and
// wall glazing. Mirror the north end panels at the south end. Estimated bays.
function bosanShed(b:Batch,st:Platform,lo:number,hi:number,a:number,z:number,f:number){
  const survey=stationSurvey(b.course.line.code,st.stop.code)
  const beam=survey.beam??0xdedacd,tile=survey.tile??0xdcd9c7
  const center=(lo+hi)/2,r=(hi-lo)/2,n=Math.ceil((z-a)/5.3)
  for(const s of [-1,1]){
    const x=(u:number)=>center+s*u,wall=x(r),q=x(r-.16)
    const ceiling=platformDetails(b.course.line.code,st.stop.code,-s*b.course.dir).ceiling
    b.sweep('base',a,z,[[wall,-1.3],[wall,3.94],[q,3.94],[q,f]],tile)
    b.sweep('glass',a,z,[[wall,3.94],[wall,4.81]],0x9fbbcc)
    b.sweep('steel',a,z,[[wall,4.81],[wall,5.75]],0x555956)
    for(const y of [f+.24,3.94,4.81])b.sweep('paint',a,z,[[q-s*.02,y-.05],[q-s*.02,y+.05]],0x6d756e)
    const roof=[[0,7.82],[1.75,7.69],[5.3,6.98],[r,5.75]]
    for(let i=1;i<roof.length;i++){
      const [u,y]=roof[i-1],[v,h]=roof[i]
      if(i>1)b.sweep('base',a,z,[[x(u),y],[x(v),h]],0x8b9089)
      else{
        // Green panes in a grid along the ridge (#4610, #30111), bright from below.
        b.sweep('base',a,z,[[x(u),y],[x(v),h]],0x7fd9bb)
        b.sweep('base',a,z,[[x(v),h-.02,3.4],[x(u),y-.02,3.4]],0x8fe0c6,1,6)
        for(const t of [.02,.36,.7])b.sweep('paint',a,z,[[x(v*t-.02),y+(h-y)*t-.07],[x(v*t+.02),y+(h-y)*t-.07]],0xe6ebe6)
        for(let d=a+1.32;d<z;d+=1.32)b.box('paint',d,x(v/2),(y+h)/2-.05,v,.05,.05,0xe6ebe6)
      }
      if(i>1&&ceiling!==undefined)b.sweep('base',a,z,[[x(u),y-lining],[x(v),h-lining]],ceiling)
      b.sweep('paint',a,z,[[x(v),h],[x(v),h-.16],[x(v-.08),h-.16],[x(v-.08),h]],beam)
      for(let j=0;j<=n;j++){
        const d=a+(z-a)*j/n
        b.rod('paint',b.coord(d,x(u),y-.17),b.coord(d,x(v),h-.17),.103,beam,.26)
      }
    }
    for(let j=0;j<=n;j++){
      const d=a+(z-a)*j/n
      if(survey.round)b.pole('paint',d,q,(f+5.75)/2,.12,5.75-f,survey.postColor??beam)
      else b.box('paint',d,q,(f+5.75)/2,.23,5.75-f,.22,survey.postColor??beam)
      b.rod('paint',b.coord(d,q,4.78),b.coord(d,x(r-1.24),5.92),.092,beam,.17)
      b.box('steel',d,x(5.3),6.05,.04,1.53,.04,0x515657)
      b.pole('lamp',d,x(5.3),5.28,.16,.082,0xfff4dd)
    }
    const width=r-4.85
    for(const end of [a,z]){
      const d=end+(end===a?.24:-.24)
      b.box('base',d,x(r-width/2),(f+5.75)/2,width,5.75-f,.15,tile)
      for(let j=0;j<12;j++){
        const h=1.31*(1-(j+.5)/12)
        b.box('base',d,x(4.85+width*(j+.5)/12),5.75+h/2,width/12,h,.15,tile)
      }
      b.rod('paint',b.coord(d,x(4.85),5.69),b.coord(d,x(4.85),7.01),.088,beam,.16)
      for(let y=f+.63;y<5.75;y+=.66)b.box('steel',d,x(r-width/2),y,width,.015,.161,0x777c76)
    }
  }
}

// Shinbundang D19 in docs/seoul-station-survey.md. Gwanggyo has cross
// ties below a wide central light. Estimated bays.
function glazedShed(b:Batch,a:number,z:number,lo:number,hi:number,steel:number,panel:number){
  const n=Math.ceil((z-a)/3.08),pitch=(z-a)/n
  const x=(i:number)=>lo+(hi-lo)*i/16
  const height=(i:number)=>5.95+2.68*(1-(i/8-1)**2)
  for(let i=0;i<16;i++){
    const u=x(i),v=x(i+1),h=height(i),k=height(i+1)
    const glass=Math.abs(i-7.5)<3
    b.sweep(glass?'glass':'base',a,z,[[u,h],[v,k]],glass?0xdbe8ec:panel)
    b.sweep('paint',a,z,[[u-.029,h],[u-.029,h-.081],[u+.029,h-.081],[u+.029,h]],steel)
    for(let j=0;j<=n;j++){
      const d=a+j*pitch
      b.rod('paint',b.coord(d,u,h-.127),b.coord(d,v,k-.127),.086,steel,.14)
    }
  }
  for(let j=0;j<n;j+=4){
    for(const side of [-1,1]){
      b.rod('paint',b.coord(a+j*pitch,x(8+3*side),height(11)-.23),
        b.coord(a+(j+1)*pitch,x(8-3*side),height(11)-.23),.048,steel,.055)
    }
  }
}

// Curved rafters and longitudinal purlins follow each platform's curvature.
// Seongsu has a central roof light, Gojan has green translucent outer spans.
// Observed ceiling colours hang just below the outer skin.
const lining=.035
function curvedCanopy(b:Batch,a:number,z:number,lo:number,hi:number,y:number,rise:number,
  steel:number,glazed:boolean|'ridge'=false,ceiling?:number){
  const n=14
  const height=(i:number)=>y+rise*(1-(2*i/n-1)**2)
  const width=(hi-lo)/n
  for(let i=0;i<n;i++){
    const x=lo+i*width,h=height(i),next=height(i+1)
    // Galmae has glass over the tracks only (18828, 5041).
    const light=glazed==='ridge'?Math.abs(i+.5-n/2)<1:glazed&&(Math.abs(i+.5-n/2)<2||i<=1||i>=n-2)
    b.sweep(light?'glass':'base',a,z,[[x,h],[x+width,next]],light?0xe9e6d8:0x747b7a)
    if(!light&&ceiling!==undefined)b.sweep('base',a,z,[[x,h-lining],[x+width,next-lining]],ceiling)
    b.sweep('paint',a,z,[[x,h-.12],[x+.071,h-.12],[x+.071,h+.03],[x,h+.03]],steel)
    for(let d=a;d<z;d+=glazed?3.12:6.24)
      b.rod('paint',b.coord(d,x,h-.154),b.coord(d,x+width,next-.154),.073,steel,.142)
  }
  for(const x of [lo,hi])b.sweep('base',a,z,[[x,y-.31],[x,y+.12]],steel)
}

// Seongsu is an enclosed train shed over four tracks and two islands.
// Outside walls turn up into the roof. The middle skylight is above the
// track pair rather than a narrow lean-to over each passenger platform.
function greenShed(b:Batch,st:Platform,lo:number,hi:number,f:number){
  const a=st.d-st.half,z=st.d+st.half,c=(lo+hi)/2,r=(hi-lo)/2+.39
  const survey=stationSurvey(b.course.line.code,st.stop.code)
  const frame=survey.beam??0x306943
  const metal=0xbac0bc,glass=0xc6d6d4
  const peak=9.23,slit=2.47
  const n=Math.ceil((z-a)/5.36),pitch=(z-a)/n
  // Curved clerestories and a second skylight above each outside track.
  const shape=[[0,peak],[slit,peak-.29],[r*.59,7.64],[r*.78,7.42],[r-1.88,6.975],[r-1.88,6.56]]
  for(let i=1;i<=6;i++){
    const t=PI*.5*i/6
    shape.push([r-1.88+1.88*Math.sin(t),5.095+1.88*Math.cos(t)])
  }
  for(const k of [-1,1]){
    const wall=c+k*r
    const top=shape[shape.length-1][1]
    const side=(q:number)=>c+k*q
    const detail=platformDetails(b.course.line.code,st.stop.code,0)
    const ceiling=detail.ceiling??survey.ceiling
    for(let j=1;j<shape.length;j++){
      const [u,y]=shape[j-1],[v,h]=shape[j],x=side(u),xx=side(v)
      const light=j===1||j>=4
      const panel=light?0xdfe3cf:0x6d7475
      b.sweep(light?'glass':'base',a,z,[[x,y],[xx,h]],panel)
      if(!light&&ceiling!==undefined)b.sweep('base',a,z,[[x,y-lining],[xx,h-lining]],ceiling)
      b.sweep('paint',a,z,[[xx,h+.044],[xx,h-.12],[xx-k*.073,h-.12],[xx-k*.073,h+.046]],frame)
      if(light&&j===1){
        for(const d of [a,z])b.box('paint',d,(x+xx)/2,y-.28,slit,.124,.272,metal)
        b.sweep('lamp',a,z,[[x,y-.06],[x+k*.153,y-.076]],0xdde8df)
      }
      for(let i=0;i<=n;i++){
        const d=a+i*pitch
        b.rod('paint',b.coord(d,x,y-.11),b.coord(d,xx,h-.11),.085,frame,.198)
        if(!light){
          b.rod('base',b.coord(d,x,y-.37),b.coord(d,xx,h-.37),.065,0x485453,.147)
          b.rod('base',b.coord(d,xx,h-.37),b.coord(d,xx,h-.14),.077,frame,.216)
        }else if(i<n){
          for(const p of [1/3,2/3]){
            const dd=d+p*pitch
            b.rod('base',b.coord(dd,x,y-.033),b.coord(dd,xx,h-.033),.038,metal,.072)
          }
        }
      }
    }
    // Brown brick, a window band and cream panels, split by green rails.
    const sill=f+1.12,head=f+2.5,x=wall-k*.146
    b.sweep('base',a,z,[[wall,-1.23],[wall,sill],[x,sill]],0x8f6a51)
    b.sweep(finish(b.kit,'brick'),a,z,[[x,-1.23],[x,sill]],0xa9714c,repeats.brick)
    b.sweep('glass',a,z,[[wall,sill],[wall,head]],glass)
    b.sweep('base',a,z,[[wall-k*.05,head],[wall-k*.05,top]],0xe6e3d0)
    for(const [y,h] of [[sill,.05],[f+1.72,.075],[head,.055],[(head+top)/2,.09],[top-.06,.055]])
      b.sweep('steel',a,z,[[wall-k*.1,y-h],[wall-k*.1,y+h],[wall+k*.055,y+h]],frame)
    for(let i=0;i<=n;i++){
      const d=a+i*pitch
      b.box('paint',d,wall,(top-1.21)/2,.258,top+1.23,.215,frame)
      if(i<n)for(let j=1;j<4;j++){
        const at=d+j*pitch/4
        b.box('base',at,wall,(head+sill)/2,.085,head-sill,.068,metal)
        b.box('base',at,wall-k*.055,(head+top)/2,.014,top-head,.022,0x9d9b8b)
      }
    }
    for(const d of [a,z]){
      const end=d===a?-1:1
      for(let j=1;j<shape.length;j++){
        const [x,y]=shape[j-1],[xx,h]=shape[j]
        b.rod('paint',b.coord(d,side(x),y-.085),b.coord(d,side(xx),h-.085),.227,frame,.302)
        b.rod('base',b.coord(d+end*.15,side(x),y+.089),b.coord(d+end*.15,side(xx),h+.089),.056,survey.fascia??0xd9dedb,.108)
      }
    }
    // Lower concourse and the fascia under the platform edge.
    b.sweep('cement',a,z,[[wall,-.91],[wall,-1.48],[wall-k*.75,-1.48]],0x888a88,1.85)
    const length=69
    b.sweep('base',st.d-length,st.d+length,[[wall-k*.22,-1.48],[wall-k*.22,-4.93],[c,-4.93]],0xc4c1b4)
    b.sweep('steel',st.d-length,st.d+length,[[wall,-2.09],[wall,-3.88]],0x486068)
    for(let j=-length;j<=length;j+=1.73)b.box('base',st.d+j,wall,-2.98,.088,1.83,.075,metal)
  }
  // Registration hangers need a solid longitudinal bearer under the
  // ridge, including when the roof ribs and the wire spans are out of phase.
  for(const x of [0,gapAt(b.course,st.d),sidingAt(b.course,st.d),gapAt(b.course,st.d)-sidingAt(b.course,st.d)]){
    const y=greenRoofHeight(lo,hi,x)
    b.sweep('steel',a,z,[[x-.105,y+.044],[x-.105,y-.088],[x+.105,y-.088],[x+.105,y+.044]],frame)
    const u=Math.abs(x-c)
    const j=shape.findIndex(p=>p[0]>=u)
    const [l,lh]=shape[j-1],[h,hh]=shape[j]
    const surface=lh+(hh-lh)*(u-l)/(h-l)-.09
    for(let i=0;i<=n;i++){
      const d=a+i*pitch
      b.box('steel',d,x,(y+surface)/2,.073,surface-y,.093,frame)
    }
  }
}
function greenRoofHeight(lo:number,hi:number,x:number){
  const v=Math.abs(x-(lo+hi)/2)
  return v>8?6.64:8.31
}

export function catenary(b:Batch,st:Platform,left:number,right:number,hub:boolean,arch:boolean,dome?:SuinRoof){
  const c=b.course,h=c.line.train.wire
  if(!h)return
  const a=platformEnd(c,st,-1),z=platformEnd(c,st,1)
  const approach=hub&&c.track.han
  const kh=c.line.code==='Kh',shed=lineShed(c,st),reach=(right-left)/2
  supports(approach?st.d-174:a,approach?st.d+174:z,d=>{
    if(c.line.code==='K9'&&st.stop.code==='901'&&(d-st.d)*c.dir < -70)return
    const gap=gapAt(c,d),siding=sidingAt(c,d)
    const han=hanLayout(c,d)
    const roads=han?[...han.positions,...hanSiding(c,d)]:[0,gap,...(siding?[siding,gap-siding]:[])]
    if(kh&&st.stop.code==='K420')roads.push(c.dir>0?-yeojuSide(c,d,-1):gap+yeojuSide(c,d,1))
    if(st.stop.name==='한대앞')roads.push(hanyangOuter(c,d)-hanyangSide(c,d,-1),gap-hanyangOuter(c,d)+hanyangSide(c,d,1))
    if(gyeongwonStation(c,st))roads.push(...gyeongwonExtra(c,d))
    if(hub&&c.line.code.startsWith('Kc'))roads.push(...yardRoads(gap/2+32*c.dir,c.dir))
    // Carry the portal over a neighbouring track that would graze its mast,
    // as with refuge track No. 3 outside the platform at Sangbong.
    const foot=[Math.min(left,Math.min(...roads)-2.61),Math.max(right,Math.max(...roads)+2.61)]
    for(const road of neighbourRoads(c,d-.1,d+.1)){
      const x=road.axis(d)
      if(foot.some(q=>Math.abs(q-x)<2.4))roads.push(x)
    }
    const min=Math.min(left,Math.min(...roads)-2.61),max=Math.max(right,Math.max(...roads)+2.61)
    const vault=deckHall(c,st)?deckSoffit:konkuk(c,st)?7.38:c.line.code==='K2'&&(st.stop.code==='237'||elevated(c,st))?6.85:st.stop.code==='209'?6.57:st.stop.code==='K116'?6.89:st.stop.code==='K115'?8.21:sinchonHall(c.line.code,st.stop.code)?7.9:hannamStation(c.line.code,st.stop.code)?hannamHanger:sindunHall(c,st,d)?6.52:underDeckHall(c,st,d)?6.46:suinSlab(c,st,d)?suinSlab(c,st,d):kh?hallHeight(st,d):st.stop.name==='한대앞'&&Math.abs(d-st.d)<8?6.65:0
    if(!hub&&!arch&&!vault&&!dome){
      // At Cheonmasan the masts stand behind the panelled walls (636).
      const out=c.line.code.startsWith('Kf')&&st.stop.code==='P129'?.75:0
      support(b,d,roads,min-out,max+out)
      return
    }
    const top=6.32
    // A roof-mounted suspension has no separate mast. Its channel is
    // supported off the concourse slab or hung from the curved rafters.
    const galmae=c.line.code.startsWith('Kf')&&st.stop.code==='P123'
    const bosan=c.line.code.startsWith('K1')&&st.stop.code==='102'
    const skylight=c.line.code==='Kg'&&st.stop.code==='D19'||c.line.code==='Ke'&&['A07','A08'].includes(st.stop.code)
    // At Hanyang the stairs to the concourse come up through this height.
    const stairwell=st.stop.code==='209'&&Math.abs(d-st.d-2)<5.5
    const dobong=c.line.code==='K7'&&st.stop.code==='710'
    const inset=stairwell?4.3:dobong?dobongsanInset(top,min,max):shed?shedInset(shed,reach,top)+Math.max(0,left-min):skylight?Math.min(2.26,(max-min)*.085):bosan?5.1:sindun(c,st)?5:konkuk(c,st)||c.line.code==='K2'&&st.stop.code==='237'?4:elevated(c,st)?4.3:galmae?2.4:hannamStation(c.line.code,st.stop.code)?hannamInset:0
    // Island canopies lie between the tracks under these halls.
    if(suinSlab(c,st,d)||underDeckHall(c,st,d))for(const x of roads)b.box('steel',d,x,top,3,.123,.32,0x797f81)
    else if(!dome)b.box('steel',d,(min+max)/2,top,max-min-2*inset,.123,.32,0x797f81)
    const underHall=c.line.code==='Kg'&&st.stop.code==='D19'&&d-a<14.26
    const soffit=underHall?6.46:hub?yongsanCeiling((d-st.d)*c.dir):0
    for(const x of new Set(roads)){
      const t=galmae?2*(x-left-.83)/(right-left-1.66)-1:2*(x-min)/(max-min)-1
      const hanger=dome?dome.at(x)-.25:bosan?7.55:shed&&!underDeckHall(c,st,d)?shedHeight(shed,reach,Math.abs(x-(left+right)/2))-.1:vault||soffit||(dobong?dobongsanChord(x,min,max):st.stop.name==='성수'?
        greenRoofHeight(left,right,x):
        Math.max(top+.1,5.95+2.68*(1-t*t)))
      if(bosan&&stationSurvey(c.line.code,st.stop.code).brace)for(const k of [-1,1])
        b.rod('steel',b.coord(d,x,top+.09),b.coord(d,x+k*1.28,7.34),.046,0x47514f,.079)
      b.box('base',d,x,(top+hanger)/2,.09,hanger-top,.12,0x757f7f)
      b.box('steel',d,x,top+.093,.52,.086,.37,0x8b9294)
      suspension(b,d,x,x<(min+max)/2?-1:1,top)
    }
  })
}

// Approximated views across the station yard from Gyeongui–Jungang.
// The Line 1 route builds these running tracks in the Han approach instead.
function yardRoads(x:number,dir:number){
  return [-22,-10,-6,6,10,22,26,38,42,54,58,70].map(q=>x+dir*q)
}
function stationYard(b:Batch,st:Platform,x:number){
  const a=st.d-137,z=st.d+137
  const roads=yardRoads(x,b.course.dir),lo=Math.min(...roads)-2,hi=Math.max(...roads)+2
  b.sweep('stone',a,z,[[lo,-8],[lo,-.58],[hi,-.58],[hi,-8]],0x80756c,2)
  supports(a,z,d=>{
    if(Math.abs(d-st.d)>st.half)support(b,d,roads,Math.min(lo-.65,-2.65),Math.max(hi+.65,gapAt(b.course,d)+2.65))
  })
  for(const q of roads){
    b.sweep('stone',a,z,[[q-1.92,-.49,.5],[q-1.24,-.26],[q+1.24,-.26],[q+1.92,-.49,.5]],0xb9b5a6,1.73)
    for(const s of [-1,1]){
      const u=q+s*.751
      b.sweep('steel',a,z,[[u-.047,-.18],[u-.037,0],[u+.037,0],[u+.047,-.18]],0x7f6053)
      b.box('base',st.d+s*136,q,.29,1.87,.92,.57,0x524842)
      b.box('paint',st.d+s*135.68,q,.52,1.96,.24,.17,0xb9772e)
    }
    for(let d=a;d<z;d+=.72)b.box('sleeper',d,q,-.212,2.24,.11,.23,0x817b76)
    aerial(b,a,z,()=>q)
  }
}

// OSM ways 299211048–52, 380135991 and 624851885. The disused sixth
// face has a fence instead of a second row of screen doors.
// No. 5 and the retired No. 6 share an island with a step down behind
// the fence. The split is estimated from the trackside photographs.
const fifthWidth=5.42
export function noryangjinAprons(c:Course,st:Platform){
  const p=hanLayout(c,st.d)!.positions,dir=c.dir,e=st.edge
  const span=(a:number,b:number,fence:number):Apron=>({left:Math.min(a,b),right:Math.max(a,b),fence:fence*dir})
  return [
    span(p[0]-dir*6.9,p[0]-dir*e,-1),
    span(p[0]+dir*e,p[1]-dir*e,-1),
    span(p[1]+dir*(4.6+e),p[2]-dir*e,-1),
    span(p[3]+dir*e,p[3]+dir*(e+fifthWidth),1)
  ]
}

function noryangjinStation(b:Batch,st:Platform,aprons:Apron[],f:number,labels:Signs){
  const c=b.course,dir=c.dir
  const at=(offset:number)=>st.d+dir*offset
  const zero=hanLayout(c,st.d)!.positions[2]+dir*2.6
  const x=(u:number)=>zero+u*dir
  const cream=0xe0ded7,slate=0x818383,trim=0xa2a8a6
  const grade=(t:number)=>c.surfaceLevel(at(t))-c.frame(at(t)).y
  const footing=(t:number,u:number,top:number,width:number,depth:number)=>{
    const ground=grade(t)-.25
    b.box('cement',at(t),x(u),(ground+top)/2,width,top-ground,depth,0xb7b5ae)
  }
  // 299211053: narrow passage at the Yongsan end, widening into the
  // ticket hall towards Noryangjin-ro. Chainages are relative to platform centre.
  const wing=(d:number,q:number,width:number,length:number)=>{
    const m=at(d),u=x(q)
    b.box('cement',m,u,7.12,width,.93,length,0x99988f)
    b.box('base',m,u,9.47,width,3.91,length,cream)
    b.box('base',m,u,11.38,width+1.12,.18,length+1.12,0x7d8583)
    b.box('paint',m,u,11.69,width+1.37,.51,length+1.37,0xc1d5d1)
    for(const s of [-1,1]){
      const end=m+s*(length/2+.075)
      // The passage has a continuous pale spandrel and paired narrow
      // sashes under a dark transom (Noryangjin Station in 2018.jpg).
      b.box('base',end,u,8.03,width,.96,.32,0xd7d7d1)
      b.box('paint',end,u,8.49,width,.088,.39,trim)
      b.box('base',end,u,11.04,width+.23,.51,.33,cream)
      const n=Math.ceil(width/1.69),pitch=(width-.46)/n
      b.box('steel',end,u,9.64,width-.42,2.29,.18,0x475457)
      b.box('steel',end,u,10.38,width-.43,.068,.24,0x373f42)
      for(let j=0;j<n;j++){
        const q=u+(j+.5-n/2)*pitch
        b.box('paint',end+s*.099,q-pitch/4,9.44,pitch*.5-.063,1.747,.036,j%5?0x758487:0x879594)
        b.box('steel',end,q,9.63,.057,2.27,.252,0x303b40)
        b.box('base',end,q-pitch*.5,9.63,.062,2.27,.252,0x454e4f)
      }
    }
    for(let j=-1;j<=1;j++)b.box('base',m+j*(length/2-.16),u,6.59,width,.28,.33,0x595e62)
  }
  wing(-129.68,-5.12,70.28,7.99)
  // The mapped ticket hall steps in along the edge of the tracks.
  wing(-144.55,-25.55,30.62,22.72)
  wing(-141.51,-9.48,1.7,16.35)
  wing(-134.5,-45.08,10.17,3.5)
  // End glazing visible from the former mainline platforms.
  b.box('steel',at(-129.68),x(30.09),9.64,.18,2.29,7.48,0x475457)
  for(let i=-2;i<=2;i++){
    const d=at(-129.68+i*1.49)
    b.box('paint',d-dir*.37,x(30.18),9.44,.039,1.75,.684,0x758487)
    b.box('steel',d,x(30.12),9.64,.19,2.27,.055,0x373f42)
  }
  b.box('steel',at(-129.68),x(30.12),10.38,.21,.068,7.48,0x373f42)
  const flank=at(-144.55)
  b.box('steel',flank,x(-10.19),9.58,.15,2.22,21.8,0x354749)
  b.box('base',flank,x(-10.19),8.03,.16,.96,21.8,0xd7d7d1)
  for(let j=-7;j<=7;j++)b.box('paint',flank+j*1.55,x(-10.09),9.58,.07,2.29,j%4?.069:.23,trim)
  for(const h of [8.43,10.26])b.box('paint',flank,x(-10.09),h,.137,.115,21.91,trim)
  for(const v of [-152,-141])for(const u of [-31,-23,-10.78]){
    b.box('cement',at(v),x(u),3.24,.76,7.15,.78,0xc6c6b9)
    b.box('base',at(v),x(u),6.33,1.41,.48,1.63,slate)
  }
  b.box('base',at(-127.65),x(-45.1),11.61,10.4,.35,10.6,cream)
  for(const v of [-130.4,-123.2])for(const u of [-42,-49.42]){
    footing(v,u,-.68,.4,.42)
    b.box('paint',at(v),x(u),5.37,.266,12.18,.29,trim)
  }
  // South street frontage. This is the blue fascia above the public
  // stairs, distinct from the windows facing the running lines.
  const street=at(-126.2)
  const tower=at(-135.41),lift=x(-49.7)
  footing(-135.41,-49.7,-.76,4.06,3.71)
  footing(-126.2,-46.03,.01,6.16,13.52)
  // Stair heights follow the model's street level. The flight from the
  // entrance down to the street returns alongside the old footbridge.
  const flight=(t0:number,t1:number,u0:number,u1:number,y0:number,y1:number,w:number)=>{
    const n=Math.ceil(Math.abs(y1-y0)/.18),step=Math.abs(t1-t0)/n
    for(let i=0;i<n;i++){
      const f=(i+.5)/n,d=at(t0+(t1-t0)*f),q=x(u0+(u1-u0)*f)
      const y=y0+(y1-y0)*f
      b.box('cement',d,q,y-.16,w,.32,step+.03,0xb8b8ae)
      b.box('steel',d,q,y,w,.014,.045,0x989c9c)
    }
    for(const k of [-1,1]){
      const a=x(u0+k*w/2),z=x(u1+k*w/2)
      for(const h of [-.32,.58,1.04]){
        b.rod(h<0?'base':'steel',b.coord(at(t0),a,y0+h),b.coord(at(t1),z,y1+h),
          h<0?.24:.04,h<0?cream:slate,h<0?.16:0)
      }
      for(let i=0;i<=10;i++)b.pole('steel',at(t0+(t1-t0)*i/10),a+(z-a)*i/10,y0+(y1-y0)*i/10+.47,.036,1.17,slate)
    }
  }
  footing(-118.49,-46.5,0,5.16,2)
  flight(-117.5,-104.1,-46.5,-47.2,0,grade(-104.1),4.76)
  b.box('steel',tower,lift,5.41,4.06,12.62,3.71,0x306258)
  // Lightbox on the street face of the lift shaft, clear of the
  // track-facing passage. The entrance itself carries a separate strip.
  b.box('paint',tower,lift,12.69,4.33,2.14,4.11,0xe6e6de)
  if(labels.liftName)b.face(labels.liftName,tower,lift-dir*2.182,12.69,3.49,1.235,-dir*HALF)
  for(const o of [-1,1])for(const i of [-1,0,1]){
    b.box('paint',tower+o*1.89,lift+1.96*i,5.45,.104,12.53,.118,0xd3d7d1)
    b.box('paint',tower+1.82*i,lift+o*2.062,5.42,.081,12.48,.117,0xd3d7d1)
  }
  for(let j=0;j<=6;j++)b.box('steel',tower,lift,.16+1.86*j,4.227,.091,3.847,0xb3bfb8)
  for(const k of [-1,1]){
    b.box('paint',tower+dir*k*.62,lift-dir*2.065,5.42,.074,12.48,.091,0xd3d7d1)
    b.box('light',tower+dir*k*.91,lift-dir*2.042,8.59,.21,4.79,.018,0x457577)
  }
  for(let j=0;j<40;j++){
    const d=street+dir*(6.72-.328*j),h=7.66*(j+1)/40
    b.box('cement',d,x(-46.03),h/2,6.16,h,.335,0xb6b6ac)
    b.box('steel',d+dir*.15,x(-46.03),h,6.1,.012,.046,0xb9bbae)
  }
  for(const k of [-1,1]){
    const u=x(-46.03+k*3.06)
    b.rod('base',b.coord(street+dir*6.74,u,.53),b.coord(street-dir*6.52,u,8.21),.584,0xe2e2d8,.19)
    b.rod('steel',b.coord(street+dir*6.74,u,1.18),b.coord(street-dir*6.52,u,8.86),.043,0x6e7777)
  }
  const entrance=at(-132.44)
  b.box('base',entrance,x(-46.03),9.13,6.09,3.01,.9,0x2f4248)
  for(let i=-2;i<=2;i++){
    const u=x(-46.03+i*1.16)
    b.box('light',entrance+dir*.462,u,9.05,1.09,2.61,.018,0x567075)
    b.box('steel',entrance+dir*.476,u+.58,9.07,.069,2.9,.071,0xa7a9a4)
    b.box('light',entrance+dir*.48,u,10.18,.83,.05,.022,0xcbd9d7)
  }
  b.box('paint',entrance+dir*.48,x(-46.03),8.69,5.92,.087,.048,0xced2cb)
  for(const t of [-129.4,-125.5])b.box('lamp',at(t),x(-46.03),11.39,1.62,.104,.19,0xe7efee)
  b.box('base',entrance+dir*.49,x(-46.03),10.82,6.12,.97,.47,cream)
  b.box('steel',entrance+dir*.76,x(-46.03),10.81,5.64,.787,.096,0x3c484c)
  b.face(labels.exterior,entrance+dir*.817,x(-46.03),10.81,5.55,.733,dir>0?PI:0)
  // Paired columns and inclined access flights from the four islands.
  for(const {left,right} of aprons){
    const q=(left+right)/2,w=Math.min(3.55,right-left-1.56)
    for(const side of [-1,1]){
      const u=q+side*w*.5
      for(const t of [-131.9,-127.4]){
        b.box('base',at(t),u,3.17,.65,7.16,.61,cream)
        b.box('cement',at(t),u,.14,.83,1.02,.85,0x8d8b84)
      }
      b.rod('base',b.coord(at(-127.4),u,4.61),b.coord(at(-125.9),u,6.75),.16,cream,.34)
    }
    b.box('base',at(-107.1),q,(f-.53)/2,right-left,f+.53,4.22,0xa8a8a1)
    // Equipment rooms and ducts sit under the high ends of the flights.
    const cabinet=at(-122.44)
    b.box('base',cabinet,q,1.61,w-.18,4.42,6.28,0xbfbfb6)
    b.box('cement',cabinet,q,.36,w-.1,1.37,6.35,0x7e817d)
    for(let k=0;k<9;k++){
      const travel=6.26*(k+.5)/9
      const height=3.81+travel*.381
      b.box('base',at(-119.31-travel),q,(height+3.79)/2,w-.18,height-3.79,.7,0xbfbfb6)
    }
    for(const side of [-1,1]){
      const wall=q+side*(w*.5-.087)
      b.box('steel',cabinet,wall,2.11,.048,1.41,1.08,0x465159)
      for(let k=0;k<6;k++)b.box('base',cabinet,wall+side*.046,1.58+k*.211,.038,.067,1.02,slate)
      b.pole('steel',at(-120.21),wall+side*.087,1.87,.081,4.46,0x697174)
      b.rod('steel',b.coord(at(-121.14),wall,4.52),b.coord(at(-120.21),wall+side*.087,4.06),.081,0x697174)
    }
    for(let i=0;i<5;i++){
      const d=at(-109.74-2.07*i)
      const top=f+.3+i*.803
      b.box('base',d,q,(top-.52)/2,w-.34,top+.52,2.08,0xb8b8ad)
    }
    for(const side of [-1,1]){
      const u=(left+right)/2+side*(right-left-.14)/2
      b.box('steel',at(-107),u,f+.61,.041,1.21,.044,0x868d8f)
      for(let i=0;i<4;i++)b.box('steel',at(-107),u,f+.28+i*.316,.038,.04,4.16,0xa2a7a7)
    }
    const run=16.82,rise=7.66-f
    for(let i=0;i<42;i++){
      const d=at(-108.98-run*(i+.5)/42),h=f+rise*(i+1)/42
      b.box('cement',d,q,h-.17,w,.33,run/42+.03,0xb7b3a9)
      b.box('base',d+dir*.176,q,h,w,.021,.043,0xdfbb51)
    }
    for(const k of [-1,1]){
      const u=q+k*w*.5
      for(const y of [-.36,.51,.98])
        b.rod(y<0?'base':'steel',b.coord(at(-109),u,f+y),b.coord(at(-125.8),u,7.66+y),y<0?.24:.028,y<0?cream:0xc1c5bd,y<0?.23:0)
      for(let j=0;j<15;j++)b.pole('steel',at(-109-1.2*j),u,f+.44+rise*j/14,.028,1.09,0x969d9b)
      b.box('steel',at(-107),q+k*.86,(5.16+f+2.43)/2,.048,5.16-f-2.43,.046,0x838c91)
    }
    // Noryangjin faces the old footbridge at its east end. The first
    // landing is under a shallow horizontal awning, then two shorter
    // overlapping corrugated roofs rise to the enclosed ticket hall.
    const trim=0x8e9aa4
    const stairY=(v:number)=>f+rise*(v-109)/run
    for(const side of [-1,1]){
      const u=q+side*(w/2+.06)
      for(let j=0;j<8;j++){
        const t=109+j*2.1,top=stairY(t+1.05)
        const lower=b.coord(at(-t),u,stairY(t)),upper=b.coord(at(-t-2.1),u,stairY(t+2.1))
        for(const h of [-.23,.22,.633,1.047]){
          const v=lower.clone(),z=upper.clone()
          v.y+=h;z.y+=h
          b.rod('base',v,z,.252,h<0?0xbebdb3:0xdcdcca,.087)
        }
        b.box('steel',at(-t-1.05),u+side*.055,top+.65,.04,1.055,.058,trim)
        b.rod('steel',b.coord(at(-t),u,stairY(t)+1.26),b.coord(at(-t-2.1),u,stairY(t+2.1)+1.26),.047,0x615d51)
      }
      // Brick kick wall and aluminium stair guard on the platform landing.
      const blockY=f+.318
      b.box('base',at(-107.14),u,blockY,.158,.651,3.93,0xa45436)
      for(let j=1;j<8;j++)b.box('base',at(-107.14),u+side*.081,f+.081*j,.009,.006,3.96,0xcbaf97)
      for(let j=0;j<15;j++)b.box('steel',at(-105.31-j*.255),u,f+.991,.028,.72,.036,0xbcbdb5)
      b.box('steel',at(-107.14),u,f+1.352,.054,.054,3.93,0xc6cbc8)
    }
    for(const [start,end,y] of [[103.6,112.9,5.22],[112.2,119.25,7.76],[118.5,126.27,10.51]]){
      const d=at(-(start+end)/2),length=end-start
      const width=w+1.02
      b.box('base',d,q,y,width,.116,length,0xacb3b3)
      for(const o of [-1,1]){
        const edge=q+o*width*.5
        b.box('base',d,edge,y-.117,.105,.389,length,trim)
        b.box('steel',d,edge+o*.059,y-.28,.018,.047,length,0x687981)
        const pos=at(-start-.34)
        b.box('base',pos,q,y-.12,width,.327,.099,trim)
        const y0=Math.max(f,stairY(start+.34))
        const col=q+o*(w*.5+.074)
        b.box('base',pos,col,(y+y0)/2,.134,y-y0,.15,0xb7bbb7)
        b.rod('steel',b.coord(pos,col,y-.91),b.coord(pos,col-o*.709,y-.09),.064,0x959b9a,.081)
        b.box('steel',d,col,y-.146,.146,.183,length,0x888e91)
      }
      for(let j=0;j<9;j++)b.box('steel',d,q+width*(j-4)/9,y-.078,.047,.044,length,0x82898b)
      for(let j=0;j<3;j++)b.box('base',at(-start-length*j/3),q,y-.169,width,.235,.086,0x8b9193)
      b.box('lamp',d,q,y-.252,.128,.054,2.42,0xe6f1ff)
    }
    b.box('rubber',at(-107),q,f+2.43,2.36,.62,.14,0x192432)
    b.face(labels.exit,at(-106.91),q,f+2.43,2.23,.55,dir===1?PI:0)
  }
  for(const q of [-38.4,-32,-23,-8,8,27]){
    b.box('base',at(-129.65),x(q),6.36,2.06,.69,7.73,0xa59f94)
    if(q<-31||q>26){
      footing(-129.65,q,6.07,.82,1.14)
      if(q<0)for(const d of [-152,-141])b.box('base',at(d),x(q),1.44,.74,10.81,.69,cream)
    }
  }
  // The separate, higher, open-sided crossing (OSM 299211059).
  // Project both OSM endpoints, preserving the 1.8 m skew across the
  // railway. All parapets and piers use the same slanted centreline.
  const skew=-1.8/110.26,yaw=Math.atan(skew)
  const crossing=(u:number)=>-95.67+skew*(u+42.14)
  const bridge=at(crossing(12.99))
  b.box('cement',bridge,x(12.99),8.07,110.28,.34,3.64,0xaaa999,yaw)
  for(const sign of [-1,1]){
    const d=bridge+sign*1.74
    const exit=sign===dir
    b.box('base',d,x(12.99),7.67,110.28,.57,.18,0xd6d0bd,yaw)
    for(const u of [-37,-21,-5,11,27,43,59]){
      const post=at(crossing(u))+sign*1.74
      b.box('base',post,x(u),9.46,.088,2.37,.07,0x7c8282)
      b.box('steel',post,x(u),10.61,1.43,.081,.18,0x777977,yaw)
    }
    for(const h of [7.37,8.31,8.92,9.42]){
      if(exit&&h>8){
        for(const [l,r] of [[-42.14,62.81],[65.27,68.12]]){
          const u=(l+r)/2
          b.box('steel',at(crossing(u))+sign*1.74,x(u),h,r-l,.061,.21,slate,yaw)
        }
      }else b.box('steel',d,x(12.99),h,110.28,.061,.21,slate,yaw)
    }
    for(let j=0;j<=86;j++){
      const u=-42.14+j*110.26/86
      if(exit&&u>62.81&&u<65.27)continue
      b.box('base',at(crossing(u))+sign*1.74,x(u),8.84,.048,1.24,.05,slate)
    }
  }
  for(const u of [-36.61,-23,-8,8,27,45,65]){
    const q=x(u),d=at(crossing(u))
    footing(crossing(u),u,7.55,.63,.91)
    b.box('base',d,q,7.29,.9,.39,4.05,cream)
    for(const k of [-1,1])b.rod('base',b.coord(d,q,5.94),b.coord(d,q+k*1.81,7.75),.112,cream,.23)
  }
  // South return stair, landing and lower flight (299211060,
  // 469337040, 299211065). The elevations are estimated.
  b.box('cement',at(-95.67),x(-43.37),8.07,2.46,.34,3.64,0xaaa999)
  flight(-97.49,-109.25,-43.31,-43.17,8.24,2.81,2.28)
  b.box('cement',at(-110.8),x(-40.68),2.64,7.36,.34,3.1,0xaaa999)
  for(const u of [-43.16,-38.23])footing(-110.8,u,2.5,.53,.64)
  flight(-109.25,-91.2,-38.23,-38.67,2.81,grade(-91.2),2.31)
  // Return over the verge at the market end. The mapped crossing stops
  // at the road, so the intermediate landing is an approximation.
  flight(-95.58,-79.4,64.04,64.04,8.24,.86,2.3)
  b.box('cement',at(-78.2),x(62.67),.69,5.06,.34,2.4,0xaaa999)
  for(const u of [61.3,64.04])footing(-78.2,u,.55,.53,.64)
  flight(-79.4,-95.65,61.3,61.3,.86,grade(-95.65),2.3)
  for(const h of [8.43,8.92,9.42])b.box('steel',at(-97.47),x(68.12),h,.05,.061,3.5,slate)
  // Former mainline faces 6 and 7 are bare, low concrete decks.
  // Keep them out of the high-platform furniture, roof and PSD loops.
  const p=hanLayout(c,st.d)!.positions
  const lowDeck=(a:number,z:number)=>{
    const u=(a+z)/2,w=Math.abs(z-a),length=2*st.half-1
    const bottom=Math.min(grade(-st.half),grade(st.half))-.25
    // The approach curves over the last cars. Bend the decks with the rails.
    const from=st.d-length/2,to=st.d+length/2,h=w/2,k=h-.06
    b.sweep('cement',from,to,[[-k,bottom],[-k,.37],[k,.37],[k,bottom]],0x817f76,1,3,()=>u)
    b.sweep('cement',from,to,[[-h,.355],[-h,.505],[h,.505],[h,.355],[-h,.355]],0xb6b5ad,1,3,()=>u)
    for(const side of [-1,1])b.sweep('base',from,to,[[-.12,.5155],[.12,.5155]],0xc5c2b7,1,3,()=>u+side*(h-.12))
    for(const d of [from,to])b.box('cement',d,u,(bottom+.505)/2,w-.02,.505-bottom,.1,0xb6b5ad)
  }
  lowDeck(p[3]+dir*(st.edge+fifthWidth),p[4]-dir*st.edge)
  lowDeck(x(24.19),x(29.81))
  for(const side of [-1,1]){
    const u=x(side*6.16)
    for(let j=0;j<3;j++){
      const q=u+j*.13
      b.pipe('steel',at(-133.65),at(-125.84),q,6.41,.047,j===0?0x836047:0x585d5b)
    }
    for(const t of [-132,-129.7,-127.4]){
      b.box('steel',at(t),u+.13,6.34,.56,.047,.075,slate)
      b.box('steel',at(t),u+.32,6.49,.05,.35,.065,slate)
    }
  }
}
