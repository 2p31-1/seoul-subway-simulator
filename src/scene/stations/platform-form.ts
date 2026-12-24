import {stairBay} from './stair-bay.ts'
import {hallAt} from './wide-hall.ts'
import * as T from 'three'
import {type Batch,HALF,PI,type ProfilePoint,random} from '../geometry.ts'
import {canvasMap,type Surfaces} from '../materials.ts'
import type {Stop} from '../../lines.ts'
import {pierPlates} from './pier-signs.ts'
import {finishPitch} from '../platform-finish.ts'
import {ribbedWall} from './ribbed-wall.ts'
import {coreCeiling} from './stone-core.ts'
import rows from '../../../native/metal/src/port/data/platform-form.json' with {type:'json'}

// Ceilings, floors and wall bases that set a station apart from the shared
// flat room. Heights are above the platform, estimated from photographs
// against 2.1 m screen-door leaves. Sources in docs/seoul-platform-form.md.
export type Ceiling='flat'|'beams'|'gable'|'raised'|'vault'|'scoop'|'cove'|'cavern'|'core'
export type Floor='checker'|'fan'|'octagon'|'patch'|'rosette'|'squares'|'clay'|'spot'|'slate'|'marble'|'grid'|'lattice'|'speckle'
/** Open metal ceilings: long slats or a square grid over the whole platform, square patches
 * behind the columns, or rafts hung below the panels along the wall. */
export type Grille='all'|'grid'|'patch'|'raft'
/** Disc of 1 m that faces the floor, for recessed downlights. */
const spot=new T.CircleGeometry(.5,20).rotateX(Math.PI/2)
export type Flight='open'|'glass'|'stone'|'lift'|'pair'
type Row={route:string,ids:string[],aisle?:false,wash?:boolean,arc?:number,arcRims?:boolean,arcGap?:string,doorBand?:string,ceiling?:Ceiling,panel?:string,inner?:string,floor?:Floor,dado?:string,dadoHeight?:number,dadoStone?:'marble'|'speckle'|'panel',lamps?:'cone'|'strip',coffer?:boolean|'doors',eave?:boolean,plank?:number,doorSpots?:boolean|'single',lampPitch?:number,lampRows?:2|3,lampLine?:boolean,lampAt?:number,tiled?:boolean,height?:number,width?:number,row?:number,jut?:[number,number],lift?:boolean|'pair'|'one'|'only',flight?:[number,number?],beside?:string,tilt?:boolean,barrel?:number,after?:number,afterColor?:string,drum?:number,down?:number,pit?:[number,number,number],hall?:[number,number,number,number,number],rib?:number,rise?:number,squares?:boolean,coveFrom?:number,stripe?:string,cross?:string,course?:string,lane?:string,laneGap?:number,laneFoot?:number,laneOn?:boolean,laneSides?:number,laneBeside?:number,stone?:string,lines?:string,stud?:string,studRows?:boolean,ladder?:string,slabs?:string,girder?:string,girderPitch?:number,girderWide?:number,girderDrop?:number,girderAt?:number,spineLamps?:boolean,narrowAt?:number[],narrowLamps?:'along',lampSpan?:number,afterSquare?:boolean,stepPost?:boolean,sleeve?:boolean,broadAt?:number[],doorLamps?:boolean,mouth?:[string,number,'round'?],well?:[number,number],cuff?:number,crest?:number,fins?:string,crossWidth?:number,crossPitch?:number,upper?:string,skirt?:string,pier?:string,pierLow?:string,pierShape?:'round'|'wall',roundel?:boolean,outer?:'curve'|'joints'|'lines',outerTop?:string,band?:string,core?:string,coreShape?:'bore'|'stripes',between?:string,betweenBand?:string,ribs?:string,bars?:string,pad?:string,groove?:string,baffle?:number,arches?:string,spine?:string,coping?:string,slats?:string,boards?:boolean,bosses?:boolean,trough?:string,bright?:number,patches?:[string,string],lining?:'bow',pierWall?:string,/** Wall between two platforms in separate tunnels. */divider?:string,grille?:string,holes?:boolean,rung?:string,cornice?:string,ribTone?:string,grilleAt?:Grille,collar?:string,edging?:string,reach?:number,bayColor?:string,trail?:number[],trailTone?:string,crossGap?:number,conduit?:boolean,spots?:boolean,tray?:boolean,tube?:false|'short',lean?:number,doorLines?:string,doorLineWidth?:number,dots?:string,chequer?:string,crown?:number,bay?:number,trailWidth?:number,trailTo?:number,bandFrom?:number,slots?:number,vents?:'round'|'square',bow?:number,domes?:boolean,heart?:[number,string],kerb?:string,flightWidth?:number,flightKind?:Flight,flightGap?:number,battens?:string}
export type Form=Readonly<{ceiling?:Ceiling,panel?:number,inner?:number,floor?:Floor,dado?:number,dadoHeight:number,dadoStone?:'marble'|'speckle'|'panel',lamps?:'cone'|'strip',coffer?:boolean|'doors',/** The ceiling curves down to the screen-door heads outside the row of tubes. */eave?:boolean,/** Width of long ceiling panels laid along the platform. */plank?:number,height:number,/** Broad side platforms: depth to the wall and to the columns, from the edge. */width?:number,row?:number,/** Beyond this distance past the centre the wall steps forward to the given depth. */jut?:[from:number,depth:number],/** Distance between the ribs of a coved ceiling. */rib?:number,rise?:number,stripe?:number,cross?:number,course?:number,lane?:number,stud?:number,studRows?:boolean,ladder?:number,slabs?:number,girder?:number,girderPitch:number,/** Broad flat cross beams of this width, tied by a slim rib. */girderWide?:number,/** Depth of those beams, and where the one along the platform runs, from the edge. */girderDrop?:number,girderAt?:number,/** Short lamps hang below the beam along the platform; the cross beams start there. */spineLamps?:boolean,/** Rows of lamps past the step of the wall, by their distance from it. */narrowAt?:number[],/** Rows of lamps where the platform is broad, by their distance from its edge. */broadAt?:number[],/** One separate lamp over every door in place of a row of tubes. */doorLamps?:boolean,/** One row of columns splits into a pair of piers of this colour, this far in front of the stairs of an island. */mouth?:readonly [color:number,ahead:number,shape?:'round'],/** Sunken bay with leaning sides in the flat ceiling of the broad part, near and far side from the edge. */well?:readonly [near:number,far:number],/** Radius of the curve between the wall and a flat ceiling. */cuff?:number,/** A barrel vault of this rise covers the narrow part past the step; the rest is flat. */crest?:number,/** Dark blades set across the platform, with tubes between them. */fins?:number,crossWidth:number,crossPitch:number,upper?:number,skirt?:number,pier?:number,pierLow?:number,pierShape?:'round'|'wall',roundel?:boolean,outer?:'curve'|'joints'|'lines',outerTop?:number,band?:number,core?:number,coreShape?:'bore'|'stripes',between?:number,ribs?:number,bars?:number,pad?:number,glow:number,
  /** Escalators beside the stairs. One stands on either side of an island and
   * against the wall of a side platform, a pair on its platform side. With
   * 'one' an island has a single escalator, with 'only' a side platform has
   * two of them and no steps. */
  lift?:boolean|'pair'|'one'|'only',
  /** Width of the stairs in the middle of an island, and how far in front of
   * them two square posts stand. */
  flight?:readonly [width:number,ahead?:number],
  /** Colour of the square piers along the stairs of a side platform. */
  beside?:number,
  /** The walls lean back and curve into the ceiling. */
  tilt?:boolean,
  /** Length of a broad bay in front of the stairs under a shallow barrel. */
  barrel?:number,
  /** Round tiled columns that go on in line with the pier past the stairs. */
  after?:number,afterColor?:number,
  /** A round column this far in front of the stairs instead of the pier. */
  drum?:number,
  /** Stairs down to another line start this far from the middle of an island. */
  down?:number,
  /** Direction of the platform, top step from the centre and sense of the
   * descent, both towards the end of the line. */
  pit?:readonly [dir:number,top:number,sense:number],
  /** Direction of the platform, line end, near and far limits from the
   * centre and depth from the edge. */
  hall?:readonly [dir:number,end:number,near:number,far:number,depth:number],
  /** Downlights over the doors in place of a row of tubes: pairs, or one
   * close row that washes the panels above the screens. */
  doorSpots?:boolean|'single',
  /** Fixtures of the narrow part that lie along the platform, unlike the rest. */
  narrowLamps?:'along',
  /** Length of a fixture across the platform. */
  lampSpan?:number,
  /** The columns past the stairs are square like the pier at their foot. */
  afterSquare?:boolean,
  /** The column in front of the step where a platform narrows is square. */
  stepPost?:boolean,
  /** Distance between fixtures along the platform. */
  lampPitch:number,
  /** Rows of fixtures side by side over the walkway. */
  lampRows?:2|3,
  /** The row over the walkway is one unbroken line of tubes. */
  lampLine?:boolean,
  /** The floor is polished until it shows every single lamp. */
    /** The vault starts above a tiled wall instead of a lining of large panels. */
  tiled?:boolean,
  /** Side platform: one row of lamps at this distance from the rear wall. */
  lampAt?:number,
  /** From the row of columns to the guiding path, towards the doors. */
  laneGap:number,
  /** The path also follows the wall where it steps forward. */
  laneOn?:boolean,
  /** Instead of the whole platform, the path starts at the stairs and turns
   * to the doors after this distance. */
  laneFoot?:number,
  /** Colour of speckled granite paving. */
  stone?:number,
  /** Square panels on a shallow vault or a cove. */
  squares?:boolean,
  /** Height at which a cove leaves the wall. */
  coveFrom:number,
  /** One path along each side of an island, this far from its edge. */
  laneSides?:number,
  /** Square columns have steel corners and stand in the stone of the wall foot. */
  sleeve?:boolean,
  /** How far the path keeps to one side of an island's single row of columns.
   * Such a path ends at the foot of the stairs. */
  laneBeside?:number,
  /** Colour of a stone grid in place of black. */
  lines?:number,
  betweenBand?:number,
  /** Colour of the open joints that run along a flat ceiling. */
  groove?:number,
  /** Metal strips along the platform that hold the ceiling boards. */
  battens?:number,
  /** Second colour of the arched panels of a vault. */
  arches?:number,
  /** Panels that slope from the ceiling down to the heads of the columns. */
  spine?:number,
  /** Wall panels that swell out like the side of a tube. */
  lining?:'bow',
  /** Light that a bright floor returns to a flat ceiling, as a factor. */
  bright?:number,
  /** A flat ceiling of narrow boards laid across the platform. */
  boards?:boolean,
  /** A flat ceiling of pressed panels, each with a round boss. */
  bosses?:boolean,
  /** Coloured trough with lamps in the ceiling along the rear wall. */
  trough?:number,
  /** Dark slats across the ceiling along the wall of a side platform. */
  slats?:number,
  /** Sloping panels between the screen doors and the ceiling of an island. */
  coping?:number,
  /** Coloured ceiling panels: across the aisles and over the columns. */
  patches?:readonly [number,number],
  /** Low panels that close the gaps between the piers. */
  pierWall?:number,
  /** Wall between two platforms in separate tunnels. */
  divider?:number,
  /** Open metal ceiling, and where it hangs. */
  grille?:number,grilleAt?:Grille,
  /** Dark square around the head of each column. */
  collar?:number,
  /** Dark course beside the columns, along each row of doors. */
  edging?:number,
  /** Radius of the bend above the wall. */
  reach?:number,
  /** Panels between the columns and the wall, parted by pale strips. */
  bayColor?:number,
  /** Guiding slabs, by their distance from the middle of the platform. */
  trail?:readonly number[],trailTone?:number,
  /** Height above the platform where the wall of a bored hall starts to lean
   * in, when that is below the name boards. */
  bow?:number,
  /** Small round lamps along the crown of a vault. */
  domes?:boolean,
  /** Width and colour of the paving around the middle columns. */
  heart?:readonly [number,number],
  /** Colour of the stone between the screen doors and the warning strip. */
  kerb?:number,
  /** Distance to the second stone course of a pair across the platform. */
  crossGap?:number,
  /** Metal duct along the top of the wall. */
  conduit?:boolean,
  /** Round downlights along the doors. */
  spots?:boolean,
  /** The middle of the ceiling rises between two lit lips. */
  tray?:boolean,
  /** False where the walkway has no lamps besides the row at the doors. */
  aisle?:false,
  /** Hidden tubes light the whole vault, which glows from end to end. */
  wash?:boolean,
  /** False where no row of tubes runs along the doors, 'short' where broad
   * lamps stand apart in place of the unbroken row. */
  tube?:false|'short',
  /** How far a bored wall leans in from above the name boards. */
  lean?:number,
  /** Course beside each row of doors, tied across between the columns. */
  doorLines?:number,doorLineWidth?:number,
  /** Single dark stones in two staggered rows along the walkway. */
  dots?:number,
  /** Two rows of alternating dark stones along the wall. */
  chequer?:number,
  /** One barrel from the wall to the doors, this much higher in the middle. */
  crown?:number,
  /** The middle of the ceiling rises by this much between two low strips. */
  bay?:number,
  /** Rise of a shallow arch over the walkway, between a flat strip along the
   * wall or the columns and the lamps over the doors. */
  arc?:number,
  /** Long lamps on both sides of the arch instead of one row at its crown. */
  arcRims?:boolean,
  /** Dark slot between the arch and the flat strips beside it. */
  arcGap?:number,
  /** Painted boards beside the lamps at the doors. */
  doorBand?:number,
  /** Width of the guiding slabs. */
  trailWidth?:number,
  /** The trail ends this far on either side of the station centre. */
  trailTo?:number,
  /** Only columns farther than this from the centre carry the surveyed band. */
  bandFrom?:number,
  /** Width of ceiling boards along the platform, with an open joint at each. */
  slots?:number,
  /** A flat ceiling of finely punched sheet. */
  holes?:boolean,
  /** Coloured strip across a punched ceiling, one every 5.6 m. */
  rung?:number,
  /** Bright metal roll where the wall of a side platform meets the ceiling. */
  cornice?:number,
  /** Colour of the joints of a cove of open slats. */
  ribTone?:number,
  /** Air outlets in the flat ceiling. */
  vents?:'round'|'square',
  /** Clear width of the stairs where it differs from the usual one. */
  flightWidth?:number,
  /** Stairs that are not enclosed: railings, glass or stone at the sides, or an escalator instead. */
  flightKind?:Flight,
  /** Walkway between the flight and the wall behind it. */
  flightGap?:number,
  /** The joints of the ceiling panels are in the map. */
  sheet:boolean,
  /** Direction of the platform whose ceiling is open between long slats. */
  baffle?:number}>
const hex=(s?:string)=>s===undefined?undefined:parseInt(s.slice(1),16)
const merged=new Map<string,Row>()
for(const r of rows as Row[])for(const id of r.ids)merged.set(r.route+'/'+id,{...merged.get(r.route+'/'+id),...r})
const forms=new Map<string,Form>()
for(const [key,r] of merged)forms.set(key,{
  ceiling:r.ceiling,panel:hex(r.panel),inner:hex(r.inner),floor:r.floor,dado:hex(r.dado),dadoHeight:r.dadoHeight??1.1,dadoStone:r.dadoStone,lamps:r.lamps,coffer:r.coffer,eave:r.eave,plank:r.plank,doorSpots:r.doorSpots,lampPitch:r.lampPitch??2.8,lampRows:r.lampRows,lampLine:r.lampLine,lampAt:r.lampAt,tiled:r.tiled,height:r.height??3.3,width:r.width,row:r.row,jut:r.jut,lift:r.lift,flight:r.flight,beside:hex(r.beside),tilt:r.tilt,barrel:r.barrel,after:r.after,afterColor:hex(r.afterColor),drum:r.drum,down:r.down,pit:r.pit,hall:r.hall,rib:r.rib,rise:r.rise,
  squares:r.squares,coveFrom:r.coveFrom??2.75,stripe:hex(r.stripe),cross:hex(r.cross),course:hex(r.course),lane:hex(r.lane),laneGap:r.laneGap??1,laneFoot:r.laneFoot,laneOn:r.laneOn,laneSides:r.laneSides,laneBeside:r.laneBeside,stone:hex(r.stone),lines:hex(r.lines),stud:hex(r.stud),studRows:r.studRows,ladder:hex(r.ladder),slabs:hex(r.slabs),girder:hex(r.girder),girderWide:r.girderWide,girderDrop:r.girderDrop,girderAt:r.girderAt,spineLamps:r.spineLamps,narrowAt:r.narrowAt,narrowLamps:r.narrowLamps,lampSpan:r.lampSpan,afterSquare:r.afterSquare,stepPost:r.stepPost,sleeve:r.sleeve,broadAt:r.broadAt,doorLamps:r.doorLamps,mouth:r.mouth&&[hex(r.mouth[0])!,r.mouth[1],r.mouth[2]],well:r.well,cuff:r.cuff,crest:r.crest,fins:hex(r.fins),girderPitch:r.girderPitch??5.6,crossWidth:r.crossWidth??.3,crossPitch:r.crossPitch??8.4,upper:hex(r.upper),
  skirt:hex(r.skirt),pier:hex(r.pier),pierLow:hex(r.pierLow),pierShape:r.pierShape,roundel:r.roundel,outer:r.outer,outerTop:hex(r.outerTop),band:hex(r.band),core:hex(r.core),coreShape:r.coreShape,between:hex(r.between),betweenBand:hex(r.betweenBand),ribs:hex(r.ribs),bars:hex(r.bars),pad:hex(r.pad),groove:hex(r.groove),baffle:r.baffle,arches:hex(r.arches),spine:hex(r.spine),lining:r.lining,pierWall:hex(r.pierWall),divider:hex(r.divider),
  grille:hex(r.grille),holes:r.holes,rung:hex(r.rung),cornice:hex(r.cornice),ribTone:hex(r.ribTone),grilleAt:r.grilleAt,collar:hex(r.collar),edging:hex(r.edging),reach:r.reach,bayColor:hex(r.bayColor),battens:hex(r.battens),
  coping:hex(r.coping),slats:hex(r.slats),boards:r.boards,bosses:r.bosses,trough:hex(r.trough),bright:r.bright,patches:r.patches&&[hex(r.patches[0])!,hex(r.patches[1])!],
  trail:r.trail,trailTone:hex(r.trailTone),crossGap:r.crossGap,conduit:r.conduit,spots:r.spots,tray:r.tray,tube:r.tube,aisle:r.aisle,wash:r.wash,lean:r.lean,doorLines:hex(r.doorLines),doorLineWidth:r.doorLineWidth,dots:hex(r.dots),chequer:hex(r.chequer),crown:r.crown,bay:r.bay,arc:r.arc,arcRims:r.arcRims,arcGap:hex(r.arcGap),doorBand:hex(r.doorBand),trailWidth:r.trailWidth,trailTo:r.trailTo,bandFrom:r.bandFrom,slots:r.slots,vents:r.vents,bow:r.bow,domes:r.domes,heart:r.heart&&[r.heart[0],hex(r.heart[1])!],kerb:hex(r.kerb),flightWidth:r.flightWidth,flightKind:r.flightKind,flightGap:r.flightGap,sheet:/^K[3-6]\//.test(key),
  // Lines 7 and 8 were surveyed from lit ceilings. The scene lamps point
  // down and leave these colours at about a fifth of the photographs.
  glow:/^K[78]\//.test(key)?2.4:1
})
/** Branch trains to Macheon share the platforms of Line 5, those of Line 1
 * to Sinchang and Seodongtan the ones under Jongno. */
export function platformForm(route:string,id:string){return forms.get(route.replace(/^K5M$/,'K5').replace(/^K1[SD]$/,'K1')+'/'+id)}

/** Tint for the yellow tactile paving, the median of 55 platform photographs. */
export const agedYellow=new T.Color(.86,.72,2.4)
/** Repeat of each floor pattern in metres: 0.4 m black and white stones,
 * fans of small setts 0.6 m across, 0.3 m clay tiles with odd patches,
 * plain yellow-brown clay, pale 0.4 m stones with a few black ones, dark
 * 0.3 × 0.6 m slabs laid aslant in running bond, 0.2 m pink tiles in
 * fours between single rows of grey stone, rings of setts 1.4 m across and
 * 0.4 m stones in two greys. Nested octagons of brown lines, each across four
 * 0.4 m tiles, take the colour laid. Then the
 * open ceilings: a square metal grid 0.15 m wide and slats 0.1 m apart. */
export const floorPitch={checker:1.6,fan:1.2,octagon:1.6,patch:4.8,rosette:2.8,squares:1.6,clay:2.4,spot:4.8,slate:1.2*Math.SQRT2,lattice:2,grille:1.2,louver:1.2,holes:.6} as const
export const formKeys=['floor-checker','floor-fan','floor-octagon','floor-patch','floor-rosette','floor-squares','floor-clay','floor-spot','floor-slate','floor-lattice','panel-grille','panel-louver','panel-holes']
const drawFloor:Record<keyof typeof floorPitch,(c:CanvasRenderingContext2D,rng:()=>number)=>void>={
  checker(c){
    c.fillStyle='#77746f';c.fillRect(0,0,512,512)
    for(let i=0;i<4;i++)for(let j=0;j<4;j++){
      c.fillStyle=(i+j)%2?'#26262a':'#eeeeea';c.fillRect(i*128+1,j*128+1,126,126)
    }
  },
  squares(c){
    c.fillStyle='#807d78';c.fillRect(0,0,512,512)
    for(let i=0;i<4;i++)for(let j=0;j<4;j++){
      c.fillStyle=(i+j)%2?'#8f8c87':'#c3c0b8';c.fillRect(i*128+1,j*128+1,126,126)
    }
  },
  fan(c){
    const R=128,tones=['#bbaea9','#c4b6b1','#b2a5a0','#bfb0ab']
    c.lineWidth=2;c.strokeStyle='#94827d'
    // Rows overlap downwards, so every fan hides the foot of the last row.
    for(let row=-2;row<10;row++)for(let col=-1;col<3;col++){
      const x=col*2*R+(row&1?R:0),y=row*R/2
      const shade=[0,1,2,3].map(k=>tones[(k*3+(row&7)+(col&1))%4])
      for(let ring=0;ring<4;ring++){
        const radius=R*(4-ring)/4
        c.fillStyle=shade[ring];c.beginPath();c.arc(x,y,radius,0,2*PI);c.fill();c.stroke()
        const n=[20,15,10,5][ring]
        for(let k=0;k<=n;k++){
          const t=PI*k/n
          c.beginPath();c.moveTo(x+radius*Math.cos(t),y-radius*Math.sin(t))
          c.lineTo(x+(radius-R/4)*Math.cos(t),y-(radius-R/4)*Math.sin(t));c.stroke()
        }
      }
    }
  },
  octagon(c,rng){
    c.fillStyle='#75716a';c.fillRect(0,0,512,512)
    for(let i=0;i<4;i++)for(let j=0;j<4;j++){
      const v=Math.round(222+rng()*20)
      c.fillStyle=`rgb(${v},${v},${v})`;c.fillRect(i*128+1.5,j*128+1.5,125,125)
    }
    c.strokeStyle='#8a7d70';c.lineWidth=3
    for(let i=0;i<2;i++)for(let j=0;j<2;j++)for(const r of [28,40,72,83,94,118]){
      c.beginPath()
      for(let k=0;k<8;k++){
        const t=PI/4*(k+.5),x=i*256+128+r*Math.cos(t),y=j*256+128+r*Math.sin(t)
        if(k)c.lineTo(x,y);else c.moveTo(x,y)
      }
      c.closePath();c.stroke()
    }
  },
  rosette(c){
    const R=128,tones=['#b5aea4','#a9a298','#bdb6ad','#a29b92']
    c.lineWidth=3;c.strokeStyle='#5f5b56'
    // Whole circles set close together, each over the edge of the last row.
    for(let row=-2;row<7;row++)for(let col=-1;col<3;col++){
      const x=col*2*R+(row&1?R:0),y=row*R
      for(let ring=0;ring<5;ring++){
        const radius=R*(5-ring)/5,n=[24,20,15,9,5][ring]
        for(let k=0;k<n;k++){
          const t=2*PI*(k+ring*.4)/n
          c.fillStyle=tones[(k*3+ring+(row&3)+(col&1))%4]
          c.beginPath();c.moveTo(x,y);c.arc(x,y,radius,t,t+2*PI/n);c.closePath();c.fill();c.stroke()
        }
      }
    }
  },
  patch(c,rng){
    const odd=new Map<string,string>()
    for(const [x,y,w,h,color] of [[2,3,4,3,'#7f7f5c'],[10,9,4,2,'#7d8488'],[13,2,2,2,'#c9b4a0'],[6,13,2,1,'#ddd8cd']] as const)
      for(let i=0;i<w;i++)for(let j=0;j<h;j++)odd.set((x+i)+','+(y+j),color)
    c.fillStyle='#66564c';c.fillRect(0,0,512,512)
    for(let i=0;i<16;i++)for(let j=0;j<16;j++){
      const base=odd.get(i+','+j)??(j===7?'#d9d5cb':['#b18c78','#aa8571','#b8937e'][Math.floor(rng()*3)])
      c.fillStyle=base;c.fillRect(i*32+1,j*32+1,30,30)
    }
  },
  clay(c,rng){
    c.fillStyle='#6d5a3a';c.fillRect(0,0,512,512)
    for(let i=0;i<8;i++)for(let j=0;j<8;j++){
      c.fillStyle=['#c09a55','#b48c48','#caa763','#a98243','#bd9650'][Math.floor(rng()*5)]
      c.fillRect(i*64+1,j*64+1,62,62)
    }
  },
  slate(c,rng){
    // Turned by 45°, four courses fill the square repeat exactly.
    const u=512/(4*Math.SQRT2),tones=['#706f6c','#666563','#7b7a76','#5e5d5b','#73706c']
    c.fillStyle='#a19a88';c.fillRect(0,0,512,512)
    c.save();c.rotate(PI/4)
    for(let i=-5;i<5;i++)for(let j=-2;j<6;j++){
      const x=((i&1)+2*j)*u,y=i*u
      // The slab one repeat away along either edge has the same tone.
      c.fillStyle=tones[(((i%4+4)%4)*2+((j+Math.floor(i/2))%2+2)%2)%5]
      c.fillRect(x+1.5,y+1.5,2*u-3,u-3)
    }
    c.restore()
    for(let n=0;n<2600;n++){c.fillStyle=n%2?'#8b8e9030':'#3b3e4030';c.fillRect(rng()*512,rng()*512,2+rng()*9,1.4)}
  },
  lattice(c,rng){
    c.fillStyle='#7d6c62';c.fillRect(0,0,512,512)
    const size=512/10
    for(let i=0;i<10;i++)for(let j=0;j<10;j++){
      c.fillStyle=i%5===4||j%5===4?['#6f6862','#77706a'][(i+j)%2]:['#c9aca0','#c3a497','#cdb2a6'][Math.floor(rng()*3)]
      c.fillRect(i*size+1,j*size+1,size-2,size-2)
    }
  },
  grille(c){
    c.fillStyle='#3a3a3a';c.fillRect(0,0,512,512);c.fillStyle='#f0f0f0'
    for(let i=0;i<8;i++){c.fillRect(i*64,0,15,512);c.fillRect(0,i*64,512,15)}
  },
  louver(c){
    c.fillStyle='#4a4a4a';c.fillRect(0,0,512,512);c.fillStyle='#d8d8d8'
    for(let i=0;i<12;i++)c.fillRect(i*512/12,0,20,512)
    c.fillStyle='#f4f4f4';c.fillRect(0,0,512,14)
  },
  holes(c){
    // One sheet of 0.6 m with 16 rows of holes and a joint around it.
    c.fillStyle='#e9e4dc';c.fillRect(0,0,512,512);c.fillStyle='#6b645b'
    for(let i=0;i<16;i++)for(let j=0;j<16;j++){c.beginPath();c.arc(i*32+16,j*32+16,6.5,0,2*PI);c.fill()}
    c.fillStyle='#8a8278';c.fillRect(0,0,512,3);c.fillRect(0,0,3,512)
  },
  spot(c,rng){
    c.fillStyle='#8a867e';c.fillRect(0,0,512,512)
    const n=12,size=512/n,black=new Set([15,47,82,113])
    for(let i=0;i<n;i++)for(let j=0;j<n;j++){
      c.fillStyle=black.has(i*n+j)?'#35332f':['#c9c4b8','#c1bbae','#cfcabf','#b9b2a6','#c6b9a9'][Math.floor(rng()*5)]
      c.fillRect(i*size+.7,j*size+.7,size-1.4,size-1.4)
    }
  }
}
/** Surfaces calls this on the first request for one of the patterned floors. */
export function formMaterials(kit:Surfaces,key:string){
  const kind=key.slice(6) as keyof typeof floorPitch
  const map=kit.keep(canvasMap(512,512,(c,w,h)=>{
    const rng=random(552)
    drawFloor[kind](c,rng)
    for(let n=0;n<4200;n++){
      c.fillStyle=n%2?'#8884':'#5553';c.fillRect(rng()*w,rng()*h,1.6,1.6)
    }
  }))
  map.wrapS=map.wrapT=T.RepeatWrapping
  kit.set(key,new T.MeshStandardMaterial({map,roughness:kind==='checker'||kind==='squares'?.28:kind==='fan'||kind==='octagon'?.7:kind==='rosette'?.36:.45}))
}

export type Room={a:number,z:number,f:number,y:number,d:number,wall:number,farWall:number,gap:number,
  aprons:readonly {left:number,right:number,fence:number}[],side:number,single:boolean,mixed?:boolean,dir:number,
  /** Openings in the floor, which mirror no lamps. */
  pits?:readonly {from:number,to:number,x:number,half:number}[],
  /** One row of columns stands on the centre line of the island. */
  row?:boolean,ceiling:number,
  /** Middle of every screen door along the platform. */
  doors?:readonly number[],
  /** Colour of the wall behind each apron, for linings that lean inwards. */
  walls:readonly number[],
  /** Lamplight on a ceiling whose colour comes from the station survey. */
  glow:number,lights?:'line'|'cross'|'along'|'panel'|'disc'|'flood'|'dash',columns:number,stairs:readonly [d:number,x:number,width:number],
  /** Holes where flights go on through the slab, instead of the one above
   * the stairs: their reach along the track and the sides of each. */
  openings?:{well:readonly [number,number],spans:readonly (readonly [number,number])[]}}

/** Part of a profile between two offsets, cut on the straight pieces. */
function clip(points:ProfilePoint[],lo:number,hi:number){
  const out:ProfilePoint[]=[]
  for(let i=0;i<points.length;i++){
    const p=points[i],q=points[i+1]
    if(p[0]>=lo&&p[0]<=hi)out.push(p)
    if(!q)break
    const cuts=[lo,hi].filter(x=>(p[0]-x)*(q[0]-x)<0)
    if(q[0]<p[0])cuts.reverse()
    for(const x of cuts){
      const t=(x-p[0])/(q[0]-p[0])
      out.push([x,p[1]+(q[1]-p[1])*t,(p[2]??1)+((q[2]??1)-(p[2]??1))*t])
    }
  }
  return out
}

/** Underside of the ceiling beside the doors, where monitors hang. */
export function edgeCeiling(form:Form|undefined,island:boolean,f:number,y:number){
  if(!form?.ceiling||form.ceiling==='cavern')return y
  if(form.ceiling==='flat'||form.crown||form.bay)return f+form.height
  if(form.ceiling==='core')return f+coreCeiling
  if(!island||form.ceiling==='cove')return f+form.height+.35
  return f+form.height+(form.ceiling==='scoop'?.32:0)
}

/** Survey photographs were taken under warm lamps. The scene lights the
 * panel again. On 80 photographs red exceeds blue by 14 at the median, on
 * the scene with a quarter of the tint removed by 32. Take three fifths. */
function lit(color:number,glow:number){
  const c=new T.Color(color),grey=.2126*c.r+.7152*c.g+.0722*c.b
  return c.lerp(new T.Color(grey,grey,grey),.6).multiplyScalar(glow)
}

/** Bright panels look paler than their paint. Beige ones lose most colour
 * in the photographs, the yellow, green and blue ones very little. */
function lamplit(hex:number,glow:number){
  const c=new T.Color(hex)
  if(glow===1)return c
  const [r,g,b]=[hex>>16,hex>>8&255,hex&255],grey=c.r*.3+c.g*.59+c.b*.11
  const beige=r>=g&&g>b&&(r-b)/r<.4
  return c.lerp(new T.Color(grey,grey,grey),beige?.45:.12).multiplyScalar(glow)
}
/** An air outlet in a ceiling h above the rail: stepped rings 0.62 m across,
 * or a square louvre. */
export function airOutlet(b:Batch,kind:'round'|'square',d:number,x:number,h:number){
  if(kind==='round')for(const [i,q] of [.31,.24,.17,.1].entries())b.place(spot,'base',d,x,h-.024-i*.004,q*2,1,q*2,i%2?0x8b8984:0xd9d7d1)
  else{
    b.box('base',d,x,h-.012,.62,.024,.62,0xd3d1cb)
    for(let i=-2;i<=2;i++)b.box('base',d+i*.105,x,h-.022,.52,.02,.05,0x55534f)
  }
}


/** Barrel vault between a flat soffit over the doors and the wall that has
 * stepped forward. A half-moon closes it where the flat ceiling begins. */
function crested(b:Batch,form:Form,r:Room,a:number,z:number,edge:number,s:number){
  const h=r.f+form.height,rise=form.crest!,near=edge-s*1.35,far=edge-s*form.jut![1],mid=(near+far)/2,half=Math.abs(near-far)/2
  const panel=form.panel===undefined&&r.glow!==1?lit(r.ceiling,r.glow):lamplit(form.panel??r.ceiling,form.glow),joint=0x6f6c66
  const at=(i:number,low=0):ProfilePoint=>{const t=PI*i/12;return [mid+s*Math.cos(t)*(half-low),h+rise*Math.sin(t)-low,.78+.24*Math.sin(t)]}
  const arch=Array.from({length:13},(_,i)=>at(i))
  b.sweep('base',a,z,[[edge-s*.05,r.y+.2,.7],[edge-s*.05,h,.9],[near,h,1]],panel,1,4.2)
  b.sweep('base',a,z,arch,panel,1,4.2)
  for(let d=a+1.4;d<z;d+=1.4)b.sweep('base',d-.012,d+.012,arch.map((_,i)=>at(i,.006)),joint)
  for(const i of [2,4,8,10]){const [x,y]=at(i,.008),[u,v]=at(i+.1,.008);b.sweep('base',a,z,[[x,y],[u,v]],joint,1,8)}
  // The half-moon, in upright panels.
  const end=s>0?a:z,tone=panel.clone().multiplyScalar(.95)
  for(let i=0;i<6;i++){
    const [x0,y0]=at(i),[x1,y1]=at(i+1),[x2,y2]=at(11-i),[x3,y3]=at(12-i)
    b.quad('base',b.coord(end,x0,h),b.coord(end,x0,y0),b.coord(end,x1,y1),b.coord(end,x1,h),tone)
    b.quad('base',b.coord(end,x2,h),b.coord(end,x2,y2),b.coord(end,x3,y3),b.coord(end,x3,h),tone)
  }
  // One unbroken pair of tubes along the crown and oval lights at the doors.
  const top=h+rise
  b.sweep('steel',a,z,[[mid-.17,top-.03],[mid-.17,top-.08],[mid+.17,top-.08],[mid+.17,top-.03]],0xc3c4c2,1,4.2)
  for(const o of [-.08,.08])b.sweep('lamp',a,z,[[mid+o-.045,top-.084],[mid+o+.045,top-.084]],0xe8f0ff,1,4.2)
  for(let d=r.d-Math.floor((r.d-a-1)/2.8)*2.8;d<z-1;d+=2.8){b.pole('lamp',d,edge-s*.8,h-.008,.13,.03,0x6e6f6d);b.pole('lamp',d,edge-s*.8,h-.022,.11,.025,0xf2f4f4)}
}

/** Height above the platform up to which the wall of a bored hall is plumb. */
const straight=2.1
/** Length of the spans along a leaning wall and the band on it. */
export const bowStep=1.05
/** How far the leaning wall of a side platform stands into the room at each
 * height above the floor. `depth` is the width of the platform and `top` the
 * height of the slab. */
export function wallBow(form:Form,depth:number,top:number):((h:number)=>number)|undefined{
  const spring=form.bow
  if(spring===undefined)return
  const reach=form.crown?(depth-.05)/2:1.2,rise=(form.crown?Math.min(form.height+form.crown,top-.12):form.height)-spring
  return h=>h<=spring?0:reach*(1-Math.sqrt(1-Math.min(1,(h-spring)/rise)**2))
}
/** Plate bent to a leaning wall. It is one unit wide and high like the flat
 * one, with its depth in metres. */
const bent=new Map<string,T.PlaneGeometry>()
export function bentPlate(bow:(h:number)=>number,at:number,height:number){
  const steps=10,depths=Array.from({length:steps+1},(_,i)=>bow(at+height*(.5-i/steps)))
  const id=depths.map(v=>v.toFixed(3)).join()
  let g=bent.get(id)
  if(!g){
    g=new T.PlaneGeometry(1,1,1,steps)
    const p=g.getAttribute('position')
    for(let i=0;i<p.count;i++)p.setZ(i,depths[i>>1])
    g.computeVertexNormals();bent.set(id,g)
  }
  return g
}

/** Draws the ceiling and its lights. The caller keeps the slab above. */
export function formCeiling(b:Batch,form:Form,r:Room){
  // The block along the island carries its own lining.
  if(form.ceiling==='core')return
  if(form.crest!==undefined&&form.jut&&r.side<0){
    const flat={...form,crest:undefined}
    for(const apron of r.aprons){
      const s=(apron.left+apron.right)/2<r.gap/2?1:-1,step=r.d+s*form.jut[0]
      formCeiling(b,flat,{...r,aprons:[apron],a:s>0?r.a:step,z:s>0?step:r.z})
      crested(b,form,r,s>0?step:r.a,s>0?r.z:step,s>0?apron.right:apron.left,s)
    }
    return
  }
  const {a,z,f,y}=r,aisle=form.height,bright=(c:number)=>lamplit(c,form.glow)
  // Only the warm ground light reaches a face that looks down. Photographs
  // of the bright ceilings are lighter and close to neutral. The narrow side
  // platforms need more of it than the islands.
  const bounce=(form.bright??1)*(r.side<0?1.2:1)
  const panel=form.bright?new T.Color(form.panel??r.ceiling).multiply(new T.Color().setRGB(bounce,bounce*1.03,bounce*1.14)):
    form.panel===undefined&&r.glow!==1?lit(r.ceiling,r.glow):bright(form.panel??r.ceiling)
  const inner=form.inner===undefined?panel:bright(form.inner),beam=form.girder===undefined?undefined:bright(form.girder)
  // Unlit, so the frame of a lamp never darkens the floor beneath it.
  const casing=0x6e6f6d
  const lamps=(fn:(d:number)=>void,step:number)=>{
    for(let d=r.d-Math.floor((r.d-a-1)/step)*step;d<z-1;d+=step)fn(d)
  }
  // Leave the well open where the stairs climb through the ceiling.
  const [foot,sx,width]=r.stairs,top=r.openings?.well??[foot-.3,foot+9.4],well=[top[0]-(form.barrel??0),top[1]] as const
  const holes=[...r.openings?.spans??[[sx-width/2-.1,sx+width/2+.1] as const]].sort((p,q)=>p[0]-q[0])
  const over=(p:number,q:number)=>holes.some(([l,h])=>q>l&&p<h)
  const inWell=(d:number,x:number,m=.7)=>d>well[0]-m&&d<well[1]+m&&over(x-.2,x+.2)
  // Suspended panels of 0.6 x 1.2 m where the map carries the joints.
  const skin=form.sheet?'ceiling-panel' as const:'base' as const
  const plane=(points:ProfilePoint[],color:number|T.Color=panel,key:'base'|'paint'|'steel'|'strip'|'panel-holes'|'panel-louver'|'ceiling-panel'|'ceiling-board'|'ceiling-boss'=color===panel||color===inner?skin:'base',step=4.2)=>{
    const span=(u:number,v:number,p:ProfilePoint[])=>{
      if(p.length<2)return
      if(key==='ceiling-board'||key==='ceiling-boss')b.sweep(key,u,v,p,color,finishPitch[key],4.2,...origin(r.d,finishPitch[key]))
      else if(key==='panel-holes'||key==='panel-louver')b.sweep(key,u,v,p,color,key==='panel-holes'?floorPitch.holes:floorPitch.louver,4.2)
      else b.sweep(key,u,v,p,color,key==='base'||key==='paint'||key==='steel'||key==='strip'?1:finishPitch[key],step)
    }
    const xs=points.map(p=>p[0])
    if(!over(Math.min(...xs),Math.max(...xs)))return span(a,z,points)
    span(a,well[0],points);span(well[1],z,points)
    let from=-99
    for(const [l,h] of holes){if(l>from)span(well[0],well[1],clip(points,from,l));from=Math.max(from,h)}
    span(well[0],well[1],clip(points,from,99))
  }
  const seams=(points:ProfilePoint[],step:number,force=!form.sheet,tone=0x6f6c66)=>{
    if(!force)return
    // One joint across the panels at every bay, a hand's breadth of shadow.
    for(let d=a+step;d<z;d+=step)if(!points.some(p=>inWell(d,p[0],0)))b.sweep('base',d-.012,d+.012,points.map(([x,h])=>[x,h-.006] as ProfilePoint),tone)
  }
  // In the bored halls the wall itself leans in, from above the name boards,
  // and its joints run on into the curve.
  const spring=form.bow??straight,rail=Math.min(1.55,spring*.74)
  const bore=(back:number,s:number,turn:number,arc:(t:number,k:number)=>ProfilePoint)=>{
    const tone=r.walls[back<r.gap/2?0:1],face=back+s*.011,lining:ProfilePoint[]=[]
    const low:ProfilePoint[]=[[face,f+.1,.75],[face,f+.25,1.07],[face,f+rail,1.31],[face,f+spring,1.25]]
    const n=form.bow===undefined?4:8
    for(let i=0;i<=n;i++){const [x,h,k]=arc(turn*i/n,1.25-.16*i/n);lining.push([x+s*.011,h,k])}
    if(form.tiled)return plane(lining,panel,'paint')
    // Short spans keep the band in front of a leaning wall on a curve.
    b.sweep('paint',a,z,low,tone,1,form.bow===undefined?3.2:bowStep)
    plane(lining,tone,'paint',form.bow===undefined?4.2:bowStep)
    const seam=[...low.slice(1),...lining.slice(1)].map(([x,h])=>[x+s*.005,h] as ProfilePoint)
    for(let d=r.d-Math.floor((r.d-a-.3)/1.4)*1.4+.7;d<z;d+=1.4)
      b.sweep('paint',d-.006,d+.006,inWell(d,back,0)&&over(back-1,back+1)?seam.slice(0,3):seam,0x6d6b67)
  }
  if(form.ceiling==='cavern'){
    const mid=r.gap/2,half=(r.farWall-r.wall)/2,arch:ProfilePoint[]=[],rise=y+.1-f-spring,turn=Math.asin(.95/rise)
    const at=(t:number,k:number):ProfilePoint=>[mid-half*Math.cos(t),f+spring+rise*Math.sin(t),k]
    bore(r.wall,1,turn,at);bore(r.farWall,-1,turn,(t,k)=>at(PI-t,k))
    for(let i=0;i<=16;i++){const t=turn+(PI-2*turn)*i/16;arch.push(at(t,.72+.3*Math.sin(t)))}
    plane(arch,panel,'base');seams(arch,5.6,true)
    // Bent tube masts stand on a kerb between the tracks and reach over both.
    b.sweep('cement',a,z,[[mid-.3,-.4],[mid-.3,.12],[mid+.3,.12],[mid+.3,-.4]],0x8f8f8b,2)
    lamps(d=>{
      b.pole('steel',d,mid,2.36,.075,4.5,0x7c7f80)
      b.pole('steel',d,mid,.16,.16,.08,0x6d7071)
      for(const o of [-1,1]){
        const p=(t:number)=>b.coord(d,mid+o*.62*(1-Math.cos(t)),4.6+.62*Math.sin(t))
        for(let i=0;i<3;i++)b.rod('steel',p(PI/6*i),p(PI/6*(i+1)),.055,0x7c7f80)
        b.rod('steel',b.coord(d,mid+o*.62,5.22),b.coord(d,mid+o*(mid-.1),5.22),.055,0x7c7f80)
      }
    },5.6)
    // Twin lamps follow both platform edges.
    for(const {left,right} of r.aprons){
      const edge=(left+right)/2<mid?right-.55:left+.55
      lamps(d=>{b.box('steel',d,edge,f+4.02,.34,.1,2.7,0x8a8d8e);b.box('lamp',d,edge,f+3.955,.27,.03,2.6,0xe8f0ff)},2.8)
    }
    return
  }
  // The grids lie just under the panels and stop at the stair well.
  const grille=(d0:number,d1:number,x0:number,x1:number,h:number)=>{
    const [p,q]=[Math.min(x0,x1),Math.max(x0,x1)],cut=over(p,q)
    const key=form.grilleAt==='all'&&!form.girderWide?'panel-louver':'panel-grille'
    for(const [u,v] of cut?[[d0,Math.min(d1,well[0])],[Math.max(d0,well[1]),d1]]:[[d0,d1]])
      if(v-u>.6)b.sweep(key,u,v,[[p,h],[q,h]],form.grille,1.2,4.2)
  }
  for(const {left,right,fence} of r.aprons){
    const mid=(left+right)/2,w=right-left,centre=r.mixed?fence===0:r.side>0&&!r.single
    // The nearer end of a side platform faces its own track.
    const s=(r.single?mid<0:mid<r.gap/2)?1:-1,edge=s>0?right:left,back=s>0?left:right
    const slats=(x:number,h:number)=>{
      b.sweep('lamp',a,z,[[x-.16,h],[x-.16,h+.09],[x+.16,h+.09],[x+.16,h]],0x4c4d4d)
      lamps(d=>b.box('lamp',d,x,h+.01,.21,.045,2.66,0xe8f0ff),2.8)
    }
    if(form.coping!==undefined)for(const o of centre?[-1,1]:[s]){
      const e=o<0?left:right,p:ProfilePoint[]=[[e-o*.06,f+aisle-.34,.9],[e-o*.42,f+aisle-.006,1.05]]
      b.sweep('paint',a,z,o<0?p:p.reverse(),form.coping)
    }
    if(form.ceiling==='flat'){
      const rim=form.eave?1.02:.05,h=f+aisle,p:ProfilePoint[]=[[left+rim,h],[right-rim,h]]
      if(!centre)p[s>0?0:1][0]=back
      // A coffer raises the panels over the wall half of a broad platform.
      const step=edge-s*w*.46,bay=centre?undefined:form.well
      const lift=(x:number)=>bay?(edge-x)*s>bay[0]+.35&&(edge-x)*s<bay[1]-.35?.42:0:form.coffer&&!centre&&(x-step)*s*(form.coffer==='doors'?-1:1)<0?.42:0
      if(form.fins!==undefined&&!centre){
        // The blades reach from the wall to a bright channel along the doors.
        const u=edge-s*1.25,[lo,hi]=[Math.min(back,u),Math.max(back,u)],deep=.26,tone=new T.Color(form.fins),dim=tone.clone().multiplyScalar(.7)
        plane([[lo,h+deep],[hi,h+deep]],tone.clone().multiplyScalar(.35));plane([[u,h+deep],[u,h+.02],[edge-s*.05,h+.02]])
        lamps(d=>{
          for(const [l,q] of d>well[0]-.1&&d<well[1]+.1?holes.reduce<[number,number][]>((free,[p,t])=>free.flatMap(([l,q])=>[[l,Math.min(q,p)],[Math.max(l,t),q]] as [number,number][]).filter(([l,q])=>q-l>.1),[[lo,hi]]):[[lo,hi]]){
            b.sweep('base',d-.03,d+.03,[[l,h],[q,h]],tone)
            for(const o of [-.03,.03])b.quad('base',b.coord(d+o,l,h),b.coord(d+o,q,h),b.coord(d+o,q,h+deep),b.coord(d+o,l,h+deep),dim)
          }
        },.35)
        slats(edge-s*.95,h-.02)
        const x=back+s*1.95
        lamps(o=>{const d=o+.175;if(!inWell(d,x,1.3)){b.box('steel',d,x,h+.06,2.5,.06,.16,casing);b.box('lamp',d,x,h+.016,2.4,.03,.12,0xe8f0ff)}},2.8)
        continue
      }
      const slatted=form.baffle===(mid<r.gap/2?r.dir:-r.dir)
      const flank=r.row&&form.spine!==undefined?1.5:1,vault=form.arc?centre?[[left+.95,mid-flank],[mid+flank,right-.95]]:[[back+s*w*.24,edge-s*.95]]:undefined,rise=Math.min(form.arc??0,y-h-.16)
      // At Misa the middle of the ceiling rises between two curved lips. Only the
      // one on the wall side is lit.
      const tray=form.tray&&!centre?[back+s*2.25,edge-s*1.75]:undefined
      if(slatted){
        // Bright slats hang below a black void with the services in it.
        const [l,q]=[p[0][0],p[1][0]],top=Math.min(h+.3,y+.03)
        plane([[l,top],[q,top]],0x17181a)
        for(let x=l+.12;x<q-.05;x+=.24)plane([[x-.035,h+.1,.6],[x-.035,h],[x+.035,h],[x+.035,h+.1,.6]],0xc9cccd)
      }else if(bay){
        // The bay runs over the broad part and breaks off at the stairs.
        const [u,v]=[edge-s*bay[0],edge-s*bay[1]],turn=form.jut?r.d+s*form.jut[0]-s*1.2:s>0?z:a
        const [from,to]=s>0?[a+3,turn]:[turn,z-3],near=edge-s*rim,deep=h+lift((u+v)/2)
        const sort=(p:ProfilePoint[])=>p[0][0]>p[1][0]?p.reverse():p
        for(const q of [[[back,h],[v,h]],[[u,h],[near,h]]] as ProfilePoint[][]){plane(sort(q));seams(q,2.4)}
        const cap=sort([[v,h],[u,h]]),top=sort([[v+s*.35,deep,.8],[u-s*.35,deep,.8]]),[lo,hi]=[cap[0][0],cap[1][0]]
        for(const [p,q] of [[a,from],[to,z]])b.sweep('base',p,q,cap,panel,1,4.2)
        const blocked=over(lo,hi)
        for(const [p,q] of blocked?[[from,well[0]-.2],[well[1]+.2,to]]:[[from,to]]){
          if(q-p<2)continue
          b.sweep('base',p+.35,q-.35,top,panel,1,4.2)
          for(let d=p+2.4;d<q-1;d+=2.4)b.sweep('base',d-.012,d+.012,top.map(([x,y,k])=>[x,y-.006,k] as ProfilePoint),0x6f6c66)
          for(const [x,o] of [[lo,1],[hi,-1]])b.quad('base',b.coord(p,x,h),b.coord(q,x,h),b.coord(q-.35,x+o*.35,deep),b.coord(p+.35,x+o*.35,deep),inner)
          for(const [d,o] of [[p,1],[q,-1]])b.quad('base',b.coord(d,lo,h),b.coord(d,hi,h),b.coord(d+o*.35,hi-.35,deep),b.coord(d+o*.35,lo+.35,deep),inner)
        }
        // Level panels close the gap beside the stairs.
        if(blocked){
          let x=lo
          for(const [l,q] of [...holes,[hi,hi] as const]){if(Math.min(l,hi)>x+.02)b.sweep('base',well[0]-.2,well[1]+.2,[[x,h],[Math.min(l,hi),h]],panel,1,4.2);x=Math.max(x,q)}
        }
      }else if(form.coffer&&!centre){
        const doors=form.coffer==='doors',raised=h+.42,near:ProfilePoint[]=[[step,doors?raised:h],[edge-s*.05,doors?raised:h]],rear:ProfilePoint[]=[[back,doors?h:raised],[step,doors?h:raised]]
        for(const q of [near,rear]){if(q[0][0]>q[1][0])q.reverse();plane(q);seams(q,1.4)}
        b.sweep('base',a,z,doors&&s<0?[[step,raised,.5],[step,h,.62]]:[[step,h,doors?.62:.42],[step,raised,doors?.5:.3]],panel,1,4.2)
      }else if(tray){
        const [t,q]=tray,rise=.42,run=.34
        plane([[back,h],[t,h]]);plane([[q,h],[edge-s*.05,h]]);plane([[t+s*run,h+rise],[q-s*run,h+rise]])
        for(const [x,o] of [[t,s],[q,-s]] as const){
          const lip:ProfilePoint[]=[]
          for(let i=0;i<=5;i++){const u=PI/2*i/5;lip.push([x+o*run*(1-Math.cos(u)),h+rise*Math.sin(u),.95-.35*Math.sin(u)])}
          if(o===s)b.sweep('strip',a,z,lip,0xe6e9ee,1,4.2)
          else plane(lip)
        }
      }else if(vault){
        const key=form.boards?'ceiling-board' as const:skin,rim=form.arcGap===undefined?0:.2
        const strip=(u:number,v:number,y0:number,color:number|T.Color,key:'base'|'ceiling-board'|'ceiling-panel')=>plane([[Math.min(u,v),y0],[Math.max(u,v),y0]],color,key)
        if(centre)strip(mid-flank,mid+flank,h,panel,key);else strip(back,vault[0][0],h,panel,key)
        for(const o of centre?[-1,1]:[s])strip((o<0?left:right)-o*.95,(o<0?left:right)-o*.05,h,panel,key)
        for(const [u,v] of vault){
          const l=Math.min(u,v),q=Math.max(u,v),axis=(l+q)/2,half=(q-l)/2,bow:ProfilePoint[]=[]
          // A low lip closes each strip. At Hangnyeoul a dark slot follows it.
          for(const [x,o] of [[l,1],[q,-1]]){
            plane(o>0?[[x,h],[x,h+.09]]:[[x,h+.09],[x,h]],panel,'base')
            if(form.arcGap!==undefined)strip(x,x+o*rim,h+.09,form.arcGap,'base')
            // Slanted shades over the columns, one unbroken row at the doors.
            if(form.arcRims&&centre&&Math.abs(x-mid)<Math.abs(axis-mid))lamps(d=>{
              if(inWell(d,x+o*.14))return
              const shade=(p:ProfilePoint[])=>o>0?p:p.reverse()
              b.sweep('steel',d-.68,d+.68,shade([[x+o*.01,h-.05,.8],[x+o*.05,h+.1,.9],[x+o*.33,h+.15,1]]),0xb9bab6)
              b.sweep('lamp',d-.62,d+.62,shade([[x+o*.05,h-.012],[x+o*.27,h+.1]]),0xe8f0ff)
            },1.75)
            else if(form.arcRims)lamps(d=>{if(!inWell(d,x+o*.1))b.box('lamp',d,x+o*.1,h+.06,.16,.05,2.66,0xe8f0ff)},2.8)
          }
          for(let i=0;i<=12;i++){const t=i/6-1;bow.push([axis+t*(half-rim),h+.09+rise*(1-t*t),1-.16*t*t])}
          plane(bow,panel,key)
          if(!form.boards)seams(bow,2.4)
          if(!form.arcRims)lamps(d=>{if(!inWell(d,axis)){b.box('steel',d,axis,h+rise+.05,.34,.08,1.34,0xc3c4c2);b.box('lamp',d,axis,h+rise+.005,.26,.03,1.24,0xe8f0ff)}},2.8)
        }
      }else if(form.boards)plane(p,panel,'ceiling-board')
      else if(form.bosses)plane(p,panel,'ceiling-boss')
      else if(form.holes){
        plane(p,panel,'panel-holes')
        if(form.rung!==undefined)for(let d=r.d-Math.floor((r.d-a-3)/5.6)*5.6;d<z-3;d+=5.6)
          if(!inWell(d,(p[0][0]+p[1][0])/2,1))b.sweep('base',d-.17,d+.17,[[p[0][0],h-.005],[p[1][0],h-.005]],form.rung)
      }
      else if(form.slots){
        // Long boards beside each other along the platform, open at the joints.
        const [u,v]=[Math.min(p[0][0],p[1][0]),Math.max(p[0][0],p[1][0])],n=Math.round((v-u)/form.slots)
        plane(p)
        for(let i=1;i<n;i++){const x=u+(v-u)*i/n;plane([[x-.013,h-.006],[x+.013,h-.006]],0x3c3d3a)}
      }else{plane(p);seams(p,form.plank?2.8:form.glow>1?1.4:2.4)}
      // Painted boards run along the inner side of the lamps at the doors.
      if(form.doorBand!==undefined)for(const o of centre?[-1,1]:[s]){
        const e=(o<0?left:right)-o*.84
        plane([[Math.min(e,e-o*.4),h-.006],[Math.max(e,e-o*.4),h-.006]],form.doorBand,'base')
      }
      if(form.cornice!==undefined&&!centre){
        const roll:ProfilePoint[]=[]
        for(let i=0;i<=6;i++){const t=PI/2*i/6;roll.push([back+s*(.012+.42*Math.sin(t)),h-.004-.42*Math.cos(t),.8+.5*Math.cos(t)])}
        plane(s>0?roll:roll.reverse(),form.cornice,'steel')
      }
      if(form.groove!==undefined)for(const t of [.16,.21,.42,.47,.68,.73]){
        const x=back+s*w*t
        plane([[x-.035,h-.004],[x+.035,h-.004]],form.groove)
      }
      if(form.battens!==undefined&&!vault){
        const [u,v]=[Math.min(p[0][0],p[1][0]),Math.max(p[0][0],p[1][0])],n=Math.max(2,Math.round((v-u)/1.25))
        for(let i=1;i<n;i++){const x=u+(v-u)*i/n;plane([[x-.03,h-.006],[x+.03,h-.006]],form.battens,'base')}
      }
      if(form.trough!==undefined&&!centre){
        // Two leaning sides, hung a little below the panels, hold the tubes.
        const at=(u:number)=>back+s*u,side=(p:ProfilePoint[])=>plane(s>0?p:p.reverse(),form.trough)
        side([[at(.3),h-.17],[at(.44),h-.008],[at(.8),h-.008],[at(.94),h-.17]])
        side([[at(.26),h-.004],[at(.26),h-.17],[at(.3),h-.17]])
        side([[at(.94),h-.17],[at(.98),h-.17],[at(.98),h-.004]])
        lamps(d=>{if(!inWell(d,at(.62)))b.box('lamp',d,at(.62),h-.05,.13,.05,1.3,0xe8f0ff)},2.8)
      }
      if(form.slats!==undefined&&!centre){
        plane([[back,h-.006],[back+s*.92,h-.006]].sort((p,q)=>p[0]-q[0]) as ProfilePoint[],0x241c18)
        for(let d=a+.2;d<z;d+=.42)if(!inWell(d,back+s*.46,.1))b.box('paint',d,back+s*.46,h-.05,.92,.1,.09,form.slats)
      }
      if(form.bayColor!==undefined&&!centre){
        const strip:ProfilePoint[]=([[back+s*.8,h-.004],[edge-s*1.9,h-.004]] as ProfilePoint[]).sort((p,q)=>p[0]-q[0])
        plane(strip,form.bayColor)
        lamps(d=>{if(!strip.some(q=>inWell(d,q[0],.3)))b.sweep('base',d-.16,d+.16,strip.map(([x])=>[x,h-.008] as ProfilePoint),panel)},2.8)
      }
      if(form.patches&&centre){
        // Two bays of a cross strip, then two bays over one row of columns.
        let n=0
        for(let d=a+4.8;d<z-4.8;d+=4.8,n++){
          const o=n%4<2?-1:1,t=n%2,lo=mid+o*(r.columns+(t?-.6:.6)),hi=mid+o*(t?r.columns+.6:w/2-.85)
          if(!inWell(d,lo,1.6)&&!inWell(d,hi,1.6))b.sweep('base',d-1.2,d+1.2,[[Math.min(lo,hi),h-.004],[Math.max(lo,hi),h-.004]],form.patches[t])
          if(!t&&!inWell(d,mid,1.6))b.sweep('base',d-1.2,d+1.2,[[mid-1.2,h-.004],[mid+1.2,h-.004]],form.patches[0])
        }
      }
      // Lines 7 and 8 have square panels, so joints also run lengthwise.
      const across=form.plank??1.4
      // The same panels and lamps go on over a hall behind the wall.
      const hall=centre?undefined:hallAt(form,r.d,s>0?r.wall:r.farWall,s,r.dir)
      if(hall){
        const {from,to,rear}=hall,l=Math.min(rear,back),q=Math.max(rear,back)
        b.sweep('base',from,to,[[l,h],[q,h]],panel,1,4.2)
        for(let x=l+across;x<q-.3;x+=across)b.sweep('base',from,to,[[x-.01,h-.006],[x+.01,h-.006]],0x6f6c66,1,30)
        for(let d=from+1.4;d<to-.3;d+=1.4)b.sweep('base',d-.012,d+.012,[[l,h-.006],[q,h-.006]],0x6f6c66)
        lamps(d=>{if(d>from+.8&&d<to-.8)for(const x of [back-s*1.2,rear+s*4.4,rear+s*1.6]){
          b.box('steel',d,x,h-.02,.29,.05,1.33,0xc3c4c2);b.box('lamp',d,x,h-.036,.2,.03,1.24,0xe8f0ff)
        }},form.lampPitch)
      }
      if(form.glow>1&&!slatted)for(let x=p[0][0]+across;x<p[1][0]-across*.36;x+=across){
        const line=(u:number,v:number)=>b.sweep('base',u,v,[[x-.01,h+lift(x)-.006],[x+.01,h+lift(x)-.006]],0x6f6c66,1,30)
        if(over(x,x)){line(a,well[0]);line(well[1],z)}else line(a,z)
      }
      for(const o of centre?[-1,1]:[s]){
        const e=o<0?left:right,curve:ProfilePoint[]=[]
        if(form.eave){
          // The head of the screen doors ends 2.92 m above the platform.
          for(let i=0;i<=5;i++){
            const t=PI/2*i/5
            curve.push([e-o*(rim-.76*Math.sin(t)),h-(aisle-2.94)*(1-Math.cos(t)),.98-.2*Math.sin(t)])
          }
          plane(curve);seams(curve,5.6)
        }else b.sweep('base',a,z,[[e-o*.05,y+.2,.7],[e-o*.05,h,.95]],panel,1,4.2)
        if(form.doorSpots==='single')lamps(d=>b.pole('lamp',d,e-o*.5,h-.012,.1,.025,0xeef2ff),1.4)
        else if(form.doorSpots)lamps(d=>{
          for(const q of [.62,1.02])b.pole('lamp',d,e-o*q,h-.012,.085,.025,0xeef2ff)
        },2.8)
        else if(form.doorLamps)for(const d of r.doors??[]){
          b.box('lamp',d,e-o*.95,h-.02,.39,.05,1.33,casing);b.box('lamp',d,e-o*.95,h-.036,.3,.03,1.24,0xe8f0ff)
        }
        else if(form.tube==='short')lamps(d=>{
          b.box('steel',d,e-o*.72,h-.03,.44,.06,1.36,casing);b.box('lamp',d,e-o*.72,h-.066,.34,.03,1.26,0xe8f0ff)
        },2.8)
        else if(form.tube!==false)slats(e-o*(form.eave?1.1:.62),h-.12)
      }
      if(form.spine!==undefined&&centre){
        // The rows of columns carry a deep beam cased in bright metal.
        // One row in the middle needs a narrower case.
        const u=r.row?.6:r.columns+.45,v=u+(r.row?.85:1.15),low=h-.72
        for(const o of [-1,1]){
          const slope:ProfilePoint[]=[[mid+o*u,low,.72],[mid+o*(u+(r.row?.37:.5)),low+.3,.88],[mid+o*v,h-.02,1.05]]
          plane(o<0?slope.reverse():slope,form.spine)
          seams(slope,1.2)
          if(!form.arcRims)lamps(d=>{if(!inWell(d,mid+o*v))b.box('lamp',d,mid+o*(v+.06),h-.06,.2,.05,2.66,0xe8f0ff)},2.8)
        }
        plane([[mid-u,low,.62],[mid,low,.6],[mid+u,low,.62]],panel)
      }
      const near=back+s*.6
      if(form.barrel&&!centre&&over(near-.1,near+.1)){
        const [l,q]=holes[0]
        stairBay(b,{from:well[0],to:top[0],lo:Math.max(l,left),hi:Math.min(q,right),s,h,panel})
      }
      // Boxed beams hang below the panels, one along the platform carrying
      // the lamps and the rest across it.
      const drop=form.girder===undefined?0:form.girderDrop??(form.girderWide?.1:.2),rib=form.girderAt!==undefined?.2:form.girderWide?.09:.27,axis=centre?mid:form.girderAt!==undefined?edge-s*form.girderAt:back+s*w*.38
      if(drop){
        const u=form.spineLamps?axis:edge-s*1.05
        lamps(d=>{if(!inWell(d,axis,.5))b.box('base',d,(back+u)/2,h-drop/2+.01,Math.abs(u-back),drop+.02,form.girderWide??.46,beam)},form.girderPitch)
        const along=inWell((well[0]+well[1])/2,axis,0)?[[a,well[0]-.4],[well[1]+.4,z]]:[[a,z]]
        if(form.spineLamps)lamps(o=>{
          const d=o+form.girderPitch/2
          if(d<z-1&&!inWell(d,axis,.5)){b.box('lamp',d,axis,h-drop-.02,.36,.05,.7,casing);b.box('lamp',d,axis,h-drop-.036,.3,.03,.62,0xe8f0ff)}
        },form.girderPitch)
        for(const [u0,u1] of along)b.sweep('base',u0,u1,[[axis-rib,h],[axis-rib,h-drop],[axis+rib,h-drop],[axis+rib,h]],beam,1,4.2)
      }
      // Fixtures over the walkway, clear of the columns and stairs.
      if(form.grille!==undefined){
        const back1=centre?mid-1.2:back+s*.12,reach=form.grilleAt==='patch'?2.3:1.5
        // Dongdaemun (#270) and Jongno 5-ga (#61, #4433) keep a metre of smooth
        // panels between the lamps over the doors and the slats.
        const rim=form.grilleAt==='all'&&form.lampLine?1.95:.95
        if(form.grilleAt==='all'||form.grilleAt==='grid')grille(a+.2,z-.2,centre?left+rim:back,centre?right-rim:edge-s*rim,h-.012)
        else for(let d=r.d-Math.floor((r.d-a-4)/12.4)*12.4;d<z-3;d+=12.4){
          const raft=form.grilleAt==='raft',x0=raft&&!centre?back+s*.6:back1,x1=centre?mid+1.2:x0+s*reach,low=raft?h-.24:h-.012
          grille(d-1.8,d+1.8,x0,x1,low)
          if(!raft||inWell(d,(x0+x1)/2,2))continue
          for(const x of [x0,x1])b.box('paint',d,x,low+.05,.03,.12,3.6,form.grille)
          for(const o of [-1.8,1.8])b.box('paint',d+o,(x0+x1)/2,low+.05,Math.abs(x1-x0),.12,.03,form.grille)
        }
      }
      const kind=r.lights??'line',rows=form.aisle===false?[]:form.broadAt&&!centre?form.broadAt.map(q=>edge-s*q):form.core!==undefined?[left+w*.25,right-w*.25]:centre?r.row?[left+w*.3,right-w*.3]:[left+w*.33,mid,right-w*.33]:tray?[back+s*.95,edge-s*.85]:vault?centre?[]:[back+s*w*.12]:form.lampAt!==undefined?[back+s*form.lampAt]:form.spineLamps?[axis-s*1.2]:form.lampRows===3?[.24,.5,.76].map(k=>edge-s*w*k):form.lampRows===2?[edge-s*w*.36,edge-s*w*.72]:form.row?[edge-s*form.row*.58,(edge-s*form.row+back)/2]:w>6.5?[edge-s*w*.38,back+s*w*.22]:[back+s*w*.38]
      if(form.lamps==='strip'&&!centre){
        // One luminous channel runs the whole length, with a cove at the wall.
        // It goes up with the middle of the ceiling where that is raised.
        const top=h+lift(axis),end=lift(axis)?3.4:0
        const run=(u:number,v:number)=>{
          b.sweep('steel',u,v,[[axis-.24,top-.004],[axis-.24,top-.03],[axis+.24,top-.03],[axis+.24,top-.004]],0xc9cac8,1,4.2)
          b.sweep('lamp',u,v,[[axis-.2,top-.034],[axis+.2,top-.034]],0xe8f0ff,1,4.2)
          for(let d=u+1.2;d<v-.2;d+=1.2)b.box('steel',d,axis,top-.036,.4,.012,.03,0xb4b6b4)
        }
        const [from,to]=s>0?[a+end,z-(end&&.4)]:[a+(end&&.4),z-end],gap=end&&.6
        if(end&&over(...[edge-s*form.well![0],edge-s*form.well![1]].sort((p,q)=>p-q) as [number,number])||inWell((well[0]+well[1])/2,axis)){run(from,well[0]-gap);run(well[1]+gap,to)}else run(from,to)
        b.sweep('lamp',a,z,[[back+s*.05,h-.02],[back+s*.13,h-.02]],0xe8f0ff,1,4.2)
        continue
      }
      // An exposed duct runs along the top of the tiled wall.
      if(form.conduit&&!centre){
        const x=back+s*.17,arc:ProfilePoint[]=[]
        for(let i=0;i<=8;i++)arc.push([x+.1*Math.cos(PI/4*i),h-.16+.1*Math.sin(PI/4*i)])
        b.sweep('steel',a+.4,z-.4,arc,0xc3c0b8,1,8)
        lamps(d=>b.box('steel',d,x,h-.12,.24,.2,.05,0x8f8c86),5.6)
      }
      // Round downlights along the doors, between the long tubes.
      if(form.spots)lamps(d=>{b.pole('lamp',d+1.4,edge-s*1.5,h-.008,.13,.03,casing);b.pole('lamp',d+1.4,edge-s*1.5,h-.022,.11,.025,0xf2f4f4)},2.8)
      // Air outlets between the fixtures.
      if(form.vents)for(const x of centre?[left+w*.2,right-w*.2]:[edge-s*w*.52])lamps(o=>{
        const d=o+1.4
        if(d>z-1||inWell(d,x))return
        airOutlet(b,form.vents!,d,x,h)
      },8.4)
      if(form.cuff&&!centre){
        // The wall panels bend over into the ceiling.
        const bend=(u:number,v:number,x:number)=>{
          if(v-u<.5)return
          const curve:ProfilePoint[]=[],q=form.cuff!
          for(let i=0;i<=5;i++){const t=PI/10*i;curve.push([x+s*(.012+q*(1-Math.cos(t))),h-.014-q*(1-Math.sin(t)),.9-.25*Math.sin(t)])}
          b.sweep('base',u,v,curve,r.walls[back<r.gap/2?0:1],1,4.2)
        }
        const step=form.jut?Math.min(z,Math.max(a,r.d+s*form.jut[0])):s>0?z:a,near=form.jut?edge-s*form.jut[1]:back
        const run=(u:number,v:number,x:number)=>{if(over(x-.1,x+.1)&&u<well[1]&&v>well[0]){bend(u,well[0],x);bend(well[1],v,x)}else bend(u,v,x)}
        run(a,step,s>0?back:near);run(step,z,s>0?near:back)
      }
      if(form.lampLine&&!(centre&&form.lampAt!==undefined)){
        const x=rows.shift()!,line=(u:number,v:number,x:number)=>{
          b.sweep('steel',u,v,[[x-.17,h-.004],[x-.17,h-.05],[x+.17,h-.05],[x+.17,h-.004]],0xc3c4c2,1,4.2)
          for(const o of [-.08,.08])b.sweep('lamp',u,v,[[x+o-.045,h-.054],[x+o+.045,h-.054]],0xe8f0ff,1,4.2)
        }
        const run=(u:number,v:number,x:number)=>{
          if(v-u<.5)return
          if(u<well[1]&&v>well[0]&&inWell((well[0]+well[1])/2,x)){if(well[0]>u)line(u,well[0],x);if(v>well[1])line(well[1],v,x)}else line(u,v,x)
        }
        // A row beside the wall follows it where the platform narrows.
        if(form.jut&&form.lampAt!==undefined){
          const step=Math.min(z,Math.max(a,r.d+s*form.jut[0])),close=edge-s*(form.jut[1]-form.lampAt)
          run(a,step,s>0?x:close);run(step,z,s>0?close:x)
        }else run(a,z,x)
      }
      const close=form.jut&&!centre?form.narrowAt?.map(q=>edge-s*(form.jut![1]-q))??[]:[],aisles=[...rows,...close]
      for(const [i,x] of aisles.entries())lamps(d=>{
        // The aisle behind the columns ends where the wall steps forward.
        const past=!!form.jut&&(d-r.d)*s>form.jut[0]-.7
        if(inWell(d,x)||(i<rows.length?(i>0||close.length>0)&&past:!past))return
        if(kind==='disc'){b.place(spot,'lamp',d,x,h-.022,.36,1,.36,casing);b.place(spot,'lamp',d,x,h-.034,.3,1,.3,0xe8f0ff)}
        else{
          const [u,v]=kind==='panel'?[.58,.58]:kind==='cross'&&!(form.narrowLamps&&i>=rows.length)?[form.lampSpan??(form.spineLamps?1.9:form.girderWide?2.5:1.24),.2]:[.2,1.24]
          const under=h+lift(x)-drop
          b.box('lamp',d,x,under-.02,u+.09,.05,v+.09,casing);b.box('lamp',d,x,under-.036,u,.03,v,0xe8f0ff)
        }
      },form.lampPitch)
      continue
    }
    if(form.ceiling==='beams'){
      // Cross beams with a tube on their underside. Shallow arches of long
      // panels span between them, from the doors to the row of columns.
      const far=centre?back+s*.05:form.row?edge-s*form.row:back+s*w*.5,near=edge-s*.05,h=f+aisle,half=(near-far)/2,points:ProfilePoint[]=[]
      for(let i=0;i<=10;i++){const u=i/5-1;points.push([far+half*(u+1),h+.34+.62*(1-u*u),.72+.2*(1-u*u)])}
      plane(points)
      // Joints run along the platform, one for each strip of the arch.
      for(const i of [2,4,6,8]){const [x,y1]=points[i];plane([[x-.012,y1-.008],[x+.012,y1-.008]],0x6f6c66)}
      if(!centre){
        plane([[back,h],[far,h]]);b.sweep('base',a,z,[[far,h,.7],[far,h+.36,.8]],panel,1,4.2)
      }
      b.sweep('base',a,z,[[near,y+.2,.7],[near,h+.34,.9]],panel,1,4.2)
      slats(edge-s*.62,h-.06)
      lamps(d=>{
        const x=far+half
        if(inWell(d,x,.9))return
        b.box('base',d,x,h+.22,Math.abs(2*half),.46,.34,inner)
        b.box('steel',d,x,h-.03,Math.abs(1.36*half),.05,.2,0xb5b1a8);b.box('lamp',d,x,h-.062,Math.abs(1.34*half),.03,.13,0xf2f3ea)
      },2.8)
      continue
    }
    if(!centre||form.ceiling==='cove'){
      if(form.crown&&!centre){
        // One barrel over the whole platform, from the foot of the wall lining
        // to the head of the doors. Its crown lies midway.
        const h=f+aisle,axis=(back+edge-s*.05)/2,half=Math.abs(axis-back),rise=Math.min(aisle+form.crown,y-f-.12)-spring,lined=straight+.8-spring
        const end=Math.asin((aisle-spring)/rise),far=half/Math.cos(end),turn=Math.asin(lined/rise),points:ProfilePoint[]=[]
        const arc=(t:number,k:number):ProfilePoint=>[axis-s*half*Math.cos(t),f+spring+rise*Math.sin(t),k]
        const over=(x:number)=>{const u=Math.min(1,Math.abs(x-axis)/((x-axis)*s>0?far:half));return f+spring+rise*Math.sqrt(1-u*u)}
        bore(back,s,turn,arc)
        for(let i=0;i<=9;i++){const t=turn+((PI/2)-turn)*i/9;points.push(arc(t,.8+.22*Math.sin(t)))}
        for(let i=1;i<=9;i++){const t=(PI/2)-((PI/2)-end)*i/9;points.push([axis+s*far*Math.cos(t),f+spring+rise*Math.sin(t),.8+.22*Math.sin(t)])}
        plane(points);seams(points,2.4,true)
        b.sweep('base',a,z,[[edge-s*.05,h],[edge-s*.05,y+.2]],panel,1,4.2)
        slats(edge-s*.62,over(edge-s*.62)-.12)
        lamps(d=>{if(inWell(d,axis))return;b.box('lamp',d,axis,over(axis)-.05,.36,.08,1.34,casing);b.box('lamp',d,axis,over(axis)-.105,.28,.03,1.24,0xe8f0ff)},2.8)
        continue
      }
      if(form.bay&&!centre){
        // The lining rolls over into a low strip with a row of lamps. Between
        // it and the strip along the doors, which has lamps too, the middle
        // rises, washed by tubes hidden behind both lips.
        const h=f+aisle,rise=aisle-spring,turn=Math.asin((straight+.8-spring)/rise),roll=1.2,points:ProfilePoint[]=[]
        const arc=(t:number,k:number):ProfilePoint=>[back+s*roll*(1-Math.cos(t)),f+spring+rise*Math.sin(t),k]
        const near=back+s*1.95,far=edge-s*1.35,axis=(near+far)/2,half=Math.abs(far-near)/2,vault:ProfilePoint[]=[]
        bore(back,s,turn,arc)
        for(let i=0;i<=5;i++)points.push(arc(turn+((PI/2)-turn)*i/5,.94+.012*i))
        points.push([near,h]);plane(points);plane([[far,h],[edge-s*.05,h]])
        for(const [x,o] of [[near,s],[far,-s]] as const){
          b.sweep('steel',a,z,[[x,h,.95],[x+o*.03,h-.05],[x+o*.24,h-.03],[x+o*.24,h+.1]],0xc9c6bd)
          b.sweep('strip',a,z,[[x+o*.04,h+.1],[x+o*.2,h+.1]],0xfff6e2)
        }
        for(let i=0;i<=14;i++){const u=i/7-1;vault.push([axis+u*half,h+.08+form.bay*Math.sqrt(1-u*u),.92+.5*u*u])}
        plane(vault,inner);seams(vault,2.4,true)
        b.sweep('base',a,z,[[edge-s*.05,h],[edge-s*.05,y+.2]],panel,1,4.2)
        slats(edge-s*.62,h-.12)
        for(const [x,g] of [[axis,h+.04+form.bay],[near-s*.36,h-.02],[far+s*.4,h-.02]])
          lamps(d=>{if(!inWell(d,x))b.box('lamp',d,x,g,.24,.03,1.3,0xe8f0ff)},2.8)
        continue
      }
      // The rear wall turns into the ceiling in a quarter ellipse.
      const lean=centre?undefined:form.lean,reach=form.reach??Math.min(lean??2.6,lean?w*.8:w*.5),points:ProfilePoint[]=[]
      const base=lean?spring:form.coveFrom,rise=aisle+.35-base,top=f+aisle+.35
      const turn=lean?Math.asin(.8/rise):0
      const arc=(t:number,k:number):ProfilePoint=>[back+s*reach*(1-Math.cos(t)),f+base+rise*Math.sin(t),k]
      if(lean)bore(back,s,turn,arc)
      for(let i=0;i<=10;i++){
        const t=turn+(PI/2-turn)*i/10
        points.push(arc(t,.78+.24*Math.sin(t)))
      }
      points.push([edge-s*.05,top])
      // Slats run along the platform, and coloured hoops hold them.
      if(form.ribTone!==undefined){plane(points,panel,'panel-louver');seams(points,form.rib??1.4,true,form.ribTone)}
      else{plane(points);seams(points,form.rib??1.4)}
      // Joints along the curve where its panels are nearly square.
      if(form.squares)for(const i of [2,5,8]){
        const [[x,h],[u,v]]=[points[i],points[i+1]],n=Math.hypot(u-x,v-h),k=.02/n
        const line=(from:number,to:number)=>b.sweep('base',from,to,[[x+s*.006,h-.006],[x+(u-x)*k+s*.006,h+(v-h)*k-.006]],0x6f6c66,1,30)
        if(inWell((well[0]+well[1])/2,x,0)){line(a,well[0]);line(well[1],z)}else line(a,z)
      }
      b.sweep('base',a,z,[[edge-s*.05,top],[edge-s*.05,y+.2]],panel,1,4.2)
      slats(edge-s*.62,top-.12)
      const over=Math.min(reach,Math.max(2.6,w*.52))
      // A tight curve leaves room for square panels over the walkway.
      if(form.reach!==undefined)lamps(d=>{
        const x=back+s*Math.max(w*.5,reach+.4)
        if(!inWell(d,x))b.box('lamp',d,x,f+aisle+.335,r.lights==='cross'?1.24:.58,.03,r.lights==='cross'?.2:.58,0xe8f0ff)
      },2.8)
      else{
        // The row hangs over the middle of the walkway, on a wide curve too.
        // A second one can follow the wall, higher up the curve.
        for(const q of form.lampRows===2?[over,1.2]:[over]){
          const x=back+s*q,h=f+base+rise*Math.sqrt(1-(1-q/reach)**2),across=r.lights==='cross'
          const lamp=(d:number,low:number,u:number,t:number,v:number,color:number)=>b.box('lamp',d,x,h-low,across?v:u,t,across?u:v,color)
          if(form.aisle!==false)lamps(d=>{if(inWell(d,x))return;lamp(d,.04,.36,.08,1.34,casing);lamp(d,.095,.28,.03,1.24,0xe8f0ff)},2.8)
        }
      }
      continue
    }
    if(form.ceiling==='vault'&&r.row){
      // A shallow vault over each aisle. Both rest on a beam along the columns.
      const h=f+aisle,top=form.rise??.6
      plane([[mid-.85,h+.3,.8],[mid-.78,h,.9],[mid+.78,h,.9],[mid+.85,h+.3,.8]])
      for(const o of [-1,1]){
        const e=o<0?left:right,foot=e-o*1.05,near=mid+o*.83,half=Math.abs(foot-near)/2,centre=(foot+near)/2,points:ProfilePoint[]=[]
        b.sweep('base',a,z,[[e-o*.05,y+.2,.7],[e-o*.05,h,.9]],panel,1,4.2)
        plane([[e-o*.05,h],[foot,h],[foot,h+.06]])
        slats(e-o*.62,h-.12)
        for(let i=0;i<=10;i++){const u=i/5-1;points.push([centre+u*half,h+.05+top*Math.sqrt(1-u*u*.98),.8+.22*(1-u*u)])}
        plane(points,inner);seams(points,1.4)
        lamps(d=>{if(!inWell(d,centre))b.box('lamp',d,centre,h+top-.02,.24,.03,1.3,0xe8f0ff)},2.8)
      }
      continue
    }
    // Islands keep a low flat ceiling beside both rows of doors. It reaches
    // past the columns, 2.5 m from the edge, so none stands in the raised bay.
    const strip=form.ceiling==='scoop'?Math.min(2.7,w*.31):Math.min(3.06,w*.355),l=left+strip,q=right-strip,h=f+aisle
    for(const o of [-1,1]){
      const e=o<0?left:right,i=o<0?l:q,top=form.ceiling==='scoop'?h+.32:h
      b.sweep('base',a,z,[[e-o*.05,y+.2,.7],[e-o*.05,top,.9]],panel,1,4.2)
      if(form.ceiling!=='scoop')plane([[e-o*.05,h],[i,h]],form.ceiling==='raised'?0xd3d1cb:panel)
      slats(e-o*.62,top-.12)
    }
    if(form.ceiling==='gable'){
      const rise=form.rise??Math.min(1.2,(q-l)*.42)
      for(const o of [-1,1]){
        const e=o<0?l:q,p:ProfilePoint[]=[[e,h,.6],[e,h+.22,.82],[mid,h+.22+rise,1.05]]
        plane(p,inner);seams([p[1],p[2]],2.8)
        if(form.rise===undefined)b.sweep('steel',a,z,[[e-o*.28,h+.02],[e-o*.05,h-.03],[e,h+.06]],0xc2c5c3)
        // Tubes climb the slope, end to end, between the ribs.
        // A shallow gable has one row along its foot instead.
        if(form.rise!==undefined)lamps(d=>b.box('lamp',d,e+o*.3,h-.012,.16,.03,1.36,0xe8f0ff),1.4)
        else lamps(d=>{
          for(const [u,v] of [[.12,.45],[.53,.86]]){
            const at=(t:number)=>b.coord(d+1.4,e+(mid-e)*t,h+.22+rise*t-.07)
            b.rod('lamp',at(u),at(v),.03,0xeef2ff,.17)
          }
        },2.8)
      }
      if(form.rise===undefined)b.sweep('steel',a,z,[[mid-.16,h+rise+.13],[mid,h+rise+.04],[mid+.16,h+rise+.13]],0xd6d7d3)
    }else if(form.ceiling==='raised'||form.ceiling==='vault'){
      const vault=form.ceiling==='vault',half=(q-l)/2,flat=vault?0:half*.34,top=form.rise??Math.min(1.35,half*.92),points:ProfilePoint[]=[]
      // Hidden tubes behind the lip wash the curve from below.
      for(const o of [-1,1]){
        const e=o<0?l:q
        // A shallow vault without hidden tubes only has a slim trim.
        if(form.rise!==undefined)b.sweep('base',a,z,[[e+o*.06,h-.004,1.02],[e-o*.03,h-.03,1.02],[e-o*.03,h+.06,1.02]],panel,1,4.2)
        else b.sweep('steel',a,z,[[e,h,.9],[e-o*.02,h-.09],[e-o*.34,h-.05],[e-o*.34,h+.14]],vault?0x8b8a86:0xb1ada4)
        if(form.rise===undefined)b.sweep('strip',a,z,[[e-o*.12,h+.12],[e-o*.3,h+.12]],vault?0xfff1d6:0xffe58c)
      }
      for(let i=0;i<=16;i++){
        const u=i/8-1,x=Math.abs(u),reach=x*half
        const rise=reach<=flat?1:Math.sqrt(Math.max(0,1-((reach-flat)/(half-flat))**2))
        points.push([mid+u*half,h+.05+top*rise,vault?.75+.55*x:.95+.75*x])
      }
      if(form.wash)plane(points,0xd3d5d4,'strip');else plane(points,inner)
      seams(points,vault?1.4:2.8)
      if(vault&&form.arches!==undefined)for(let d=a+.7;d<z-.7;d+=1.4)if(!points.some(p=>inWell(d,p[0],0)))
        b.sweep('base',d-.35,d+.35,points.map(([x,h,q])=>[x,h-.004,q] as ProfilePoint),form.arches)
      // Square panels: joints also follow the platform on a shallow vault.
      if(form.squares)for(let i=1;i<10;i++){
        const u=i/5-1,x=mid+u*half,rise=h+.044+top*Math.sqrt(Math.max(0,1-u*u))
        const line=(from:number,to:number)=>b.sweep('base',from,to,[[x-.012,rise],[x+.012,rise]],0x6f6c66,1,30)
        if(inWell((well[0]+well[1])/2,x,0)){line(a,well[0]);line(well[1],z)}else line(a,z)
      }
      if(vault)lamps(d=>{for(const x of [(left+l)/2+.5,(right+q)/2-.5])b.box('lamp',d,x,h-.012,.24,.03,1.22,0xe8f0ff)},2.8)
      else lamps(d=>{
        for(const x of [left+1.5,l-.38,q+.38,right-1.5]){
          b.pole('lamp',d,x,h-.008,.13,.03,casing);b.pole('lamp',d,x,h-.02,.1,.025,0xfff8ea)
        }
        for(const x of [mid-.42,mid+.42])b.pole('lamp',d+1.4,x,h+top+.035,.07,.025,0xfff3cf)
      },2.8)
      if(form.domes)lamps(d=>{
        const x=mid,k=h+.05+top
        if(!inWell(d,x)){b.pole('steel',d,x,k-.01,.12,.03,0xc9c7c1);b.pole('lamp',d,x,k-.045,.075,.05,0xfff6e4)}
      },5.6)
      if(form.lamps==='cone')for(let d=r.d-Math.floor((r.d-a-6)/16.8)*16.8+8.4;d<z-3;d+=16.8)shade(b,d,mid,h+.02)
    }else{
      // The middle soffit hangs lower and rolls up into the aisles.
      const low=h-.12,points:ProfilePoint[]=[[left+.05,h+.32]]
      for(const o of [-1,1]){
        const curve:ProfilePoint[]=[]
        for(let i=0;i<=8;i++){
          const t=PI/2*i/8,e=o<0?l:q
          curve.push([e+o*(1.05*Math.cos(t)),low+.44*(1-Math.sin(t)),1.05-.35*Math.sin(t)])
        }
        points.push(...(o<0?curve:curve.reverse()))
      }
      points.push([right-.05,h+.32])
      plane(points);seams(points,1.4)
      for(const x of r.row?[l+.3,q-.3]:[mid])lamps(d=>b.box('lamp',d,x,low-.015,.24,.03,1.5,0xe8f0ff),2.8)
    }
  }
}

/** Large cone hung in the raised bay, matt grey outside, crimson inside. */
function shade(b:Batch,d:number,x:number,y:number){
  const n=24,top=y+1.02
  const at=(t:number,r:number,h:number)=>b.coord(d+r*Math.cos(t),x+r*Math.sin(t),h)
  for(let i=0;i<n;i++){
    const t=2*PI*i/n,u=2*PI*(i+1)/n,g=.55+.12*Math.cos(t-1)
    b.quad('base',at(t,.98,y),at(u,.98,y),at(u,.5,top),at(t,.5,top),new T.Color(g,g*.95,g*.86))
    b.quad('light',at(t,.9,y+.03),at(u,.9,y+.03),at(u,.3,y+.32),at(t,.3,y+.32),0xb3243c)
    b.quad('base',at(t,.98,y),at(u,.98,y),at(u,.9,y+.03),at(t,.9,y+.03),0xd8d3c6)
  }
  b.pole('lamp',d,x,y+.3,.3,.04,0xffd9c8)
  b.pole('steel',d,x,top+.2,.02,.4,0x8a8c8b)
}

/** Last arguments of a sweep that counts its joints from the station. Far
 * down a line the repeats run out of digits and straight joints fray. */
const origin=(centre:number,pitch:number)=>[undefined,undefined,false,undefined,Math.round(centre/pitch)*pitch] as const

/** Stone base along the wall, up to a handrail. Name boards sit above it. */
export function formDado(b:Batch,form:Form,a:number,z:number,x:number,s:number,f:number,tile=0xe2ddcc,centre=(a+z)/2){
  if(form.lining==='bow'){
    // The panels stand forward at the floor, lean back to the wall at the
    // height of the lettering and close over the aisle below hidden tubes.
    const bow=[[.12,.34],[.4,.16],[.8,.06],[1.35,.03],[1.95,.06],[2.25,.17],[2.55,.33],[2.9,.6]]
    const line=(o:number)=>bow.map(([h,q],i)=>[x+s*(q+o),f+h,.72+.05*i] as ProfilePoint)
    b.sweep('wall-panel',a,z,line(0),tile,finishPitch['wall-panel'],1.6,...origin(centre,finishPitch['wall-panel']))
    b.sweep('rubber',a,z,[[x+s*.36,f],[x+s*.36,f+.12],[x+s*.3,f+.13]],0x2b2c2e)
    b.sweep('strip',a,z,[[x+s*.58,f+2.91],[x+s*.3,f+form.height-.04]],0xf4f7ff)
    // A ring of dark marble closes every fourth bay.
    for(let d=centre-Math.floor((centre-a-9.4)/18.8)*18.8-9.4;d<z-.3;d+=18.8)if(d>a+.3)
      b.sweep('granite',d-.19,d+.19,line(.012),0x6d7073,1.2,.38)
  }
  // Tiles above the line-coloured band can differ from those below it.
  if(form.upper!==undefined)b.sweep('wall-square',a,z,[[x+s*.006,3.23],[x+s*.006,f+form.height+.4]],form.upper,finishPitch['wall-square'],1.6,...origin(centre,finishPitch['wall-square']))
  if(form.ribs!==undefined)ribbedWall(b,a,z,x,s,f,form.height,form.ribs)
  if(form.dado===undefined)return
  const h=f+form.dadoHeight
  const map=`wall-${form.dadoStone??'granite'}` as const
  b.sweep(map,a,z,[[x+s*.016,f+.1],[x+s*.016,h]],form.dado,finishPitch[map])
  b.sweep('steel',a,z,[[x+s*.012,h],[x+s*.045,h+.012],[x+s*.012,h+.03]],0x8d9091)
}

/** Lane of one escalator with its balustrades. */
export const liftWidth=1.3
/** A stopped escalator on the slope of the stairs beside it. The treads are
 * narrower than a flight of stairs, which keeps passengers on the stairs. */
export function escalator(b:Batch,d:number,x:number,f:number,count:number,side=0x4f8f72){
  const run=.292,rise=.157,length=Math.hypot(run,rise)*count,angle=Math.atan(rise/run),mid=d+count*run/2,h=f+count*rise/2
  for(let j=0;j<count;j++){
    const top=f+(j+1)*rise
    b.box('rubber',d+j*run,x,top-.2,.94,.4,run+.002,0x2b2d30)
    b.box('steel',d+j*run-.135,x,top,.94,.012,.03,0x6b6e70)
  }
  for(const o of [-1,1]){
    const q=x+o*(liftWidth/2-.09)
    b.box('steel',mid,q,h-.02,.14,.42,length,0x8d9294,0,angle)
    b.box('paint',mid,q,h+.5,.05,.66,length,side,0,angle)
    b.box('rubber',mid,q,h+.87,.1,.07,length,0x1d2223,0,angle)
    b.box('steel',d-.45,q,f+.42,.13,.84,.62,0x8d9294)
    b.box('rubber',d-.45,q,f+.88,.11,.08,.7,0x1d2223)
  }
  b.box('steel',d-.55,x,f+.012,1.06,.024,.8,0x8a8b8a)
}
/** What closes the sides of a flight in place of the tiled shaft. */
export function flightSides(b:Batch,kind:Flight,d:number,x:number,f:number,count:number,width:number){
  const run=.292,rise=.157,length=Math.hypot(run,rise)*count,angle=Math.atan(rise/run),mid=d+count*run/2,h=f+count*rise/2
  if(kind==='lift'||kind==='pair'){
    const broad=kind==='pair'?liftWidth*2-.1:1.2
    for(const o of kind==='pair'?[-.5,.5]:[0])escalator(b,d,x+o*liftWidth,f,count,0xb3bab9)
    // The truss is boxed in down to the floor.
    b.box('steel',mid,x,h-.5,broad,.5,length,0xa9acac,0,angle)
    for(let j=4;j<count;j+=2)b.box('paint',d+(j+.5)*run,x,f+(j*rise-.6)/2,broad-.04,Math.max(.02,j*rise-.6),run*2,0xb9b8b3)
    return
  }
  for(const o of [-1,1]){
    const q=x+o*(width/2-.02)
    if(kind==='stone'){
      b.box('granite',mid,q,h+.28,.2,.86,length,0x9d9b96,0,angle)
      b.box('granite',mid,q,h+.74,.26,.07,length+.1,0xb3b1ab,0,angle)
      b.box('granite',d-.2,q,f+.5,.3,1,.34,0xa5a39e)
      continue
    }
    for(let j=0;j<=count;j+=5)b.pole('steel',d+j*run,q,f+j*rise+.52,.022,.92,0xc4c6c4)
    if(kind==='open')for(const e of [.3,.46,.62,.78])
      b.rod('steel',b.coord(d,q,f+e),b.coord(d+count*run,q,f+count*rise+e),.012,0xb9bbba)
    else for(let j=0;j<count;j+=5){
      const k=Math.min(count,j+5),at=(i:number,up:number)=>b.coord(d+i*run,q,f+i*rise+up)
      b.quad('glass',at(j,.9),at(j,.14),at(k,.14),at(k,.9),0xc9dcd8)
    }
  }
}
export type WallRun=[x:number,sign:number,a:number,z:number]
/** One wall in stretches of equal depth. The far wall belongs to the other
 * direction, so its step lies at the opposite end of the station. */
export function wallRuns(form:Form|undefined,a:number,z:number,d:number,x:number,sign:number,dir?:number):WallRun[]{
  const hall=hallAt(form,d,x,sign,dir)
  if(hall)return [[x,sign,a,hall.from],[hall.rear,sign,hall.from,hall.to],[x,sign,hall.to,z]]
  if(!form?.jut||form.width===undefined)return [[x,sign,a,z]]
  const [from,depth]=form.jut,at=d+sign*from,face=x+sign*(form.width-depth)
  return sign>0?[[x,sign,a,at],[face,sign,at,z]]:[[face,sign,a,at],[x,sign,at,z]]
}
/** The tiled end where the wall steps forward. */
export function formStep(b:Batch,form:Form,d:number,x:number,sign:number,f:number,top:number,key:string,tile:number,color:number){
  if(!form.jut||form.width===undefined)return
  const at=d+sign*form.jut[0],face=x+sign*(form.width-form.jut[1])
  const point=(u:number,h:number)=>b.coord(at,u,h),lit=(k:number)=>new T.Color(color).multiplyScalar(k)
  // The courses run upwards in the texture, as on the wall itself.
  for(const [lo,hi,k] of [[-.36,.86,.36],[.86,1.8,.74],[1.8,top,.95]] as const)
    b.quad(key,point(x,hi),point(x,lo),point(face,lo),point(face,hi),lit(k),tile)
  b.box('base',at-sign*.006,(x+face)/2,f+.06,Math.abs(face-x),.12,.012,0x2a2829)
}

/** Patterned stones or two bands of coloured stone, laid over the paving. */
export function formFloor(b:Batch,form:Form,a:number,z:number,left:number,right:number,f:number,inset:[number,number],stairs?:readonly [d:number,x:number,width:number],posts?:[number,number],centre=(a+z)/2){
  const lo=left+inset[0],hi=right-inset[1]
  if(form.stripe!==undefined&&form.floor==='clay'){
    // White joints beside both rows of columns and across at each bay.
    for(const x of [left+1.95,right-1.95])b.sweep('paving',a,z,[[x-.06,f+.011],[x+.06,f+.011]],form.stripe,finishPitch.paving,1.55)
    for(let d=a+1.55;d<z-.5;d+=3.1)b.sweep('paving',d-.05,d+.05,[[lo,f+.012],[hi,f+.012]],form.stripe,finishPitch.paving,1.55)
  }else if(form.stripe!==undefined)for(const t of [.36,.66]){
    const x=left+(right-left)*t
    b.sweep('paving',a,z,[[x-.2,f+.004],[x+.2,f+.004]],form.stripe,finishPitch.paving,1.55,...origin(centre,finishPitch.paving))
  }
  // One dark course beside the columns, along each row of doors.
  if(form.edging!==undefined)for(const [x,s,wall] of [[left,1,inset[0]<1],[right,-1,inset[1]<1]] as const)
    if(!wall)b.sweep('paving',a,z,[[x+s*1.76,f+.004],[x+s*2.12,f+.004]],form.edging,finishPitch.paving,1.55)
  if(form.heart){
    const x=(left+right)/2,half=form.heart[0]/2
    b.sweep('paving',a,z,[[x-half,f+.003],[x+half,f+.003]],form.heart[1],finishPitch.paving,1.55,...origin(centre,finishPitch.paving))
  }
  if(form.kerb!==undefined)for(const [x,s,wall] of [[left,1,inset[0]<1],[right,-1,inset[1]<1]] as const){
    const near=x+s*.08,far=x+s*.48
    if(!wall)b.sweep('paving',a,z,[[Math.min(near,far),f+.004],[Math.max(near,far),f+.004]],form.kerb,finishPitch.paving,1.55)
  }
  // Guiding slabs for the blind, offset from the middle of the platform. On a
  // platform with a wall the offset runs towards the wall. Older stations
  // keep pale slabs instead of yellow ones.
  const reach=form.trailTo===undefined?[a,z]:[Math.max(a,(a+z)/2-form.trailTo),Math.min(z,(a+z)/2+form.trailTo)]
  for(const at of form.trail??[]){
    const x=(left+right)/2+(inset[0]<1?-at:at),half=(form.trailWidth??.3)/2,line=[[x-half,f+.009],[x+half,f+.009]] as ProfilePoint[]
    if(form.trailTone===undefined)b.sweep('ribs',reach[0],reach[1],line,agedYellow,.3)
    else if(form.trailWidth)b.sweep('paving',reach[0],reach[1],line,form.trailTone,finishPitch.paving,1.55)
    else b.sweep('base',reach[0],reach[1],line,form.trailTone)
  }
  // Short bars of coloured stone in two staggered rows.
  if(form.bars!==undefined)for(let d=a+2,i=0;d<z-1;d+=2.4,i++){
    const x=left+(right-left)*(i%2?.36:.66)
    b.sweep('paving',d-.2,d+.2,[[x-.6,f+.004],[x+.6,f+.004]],form.bars,finishPitch.paving,1.55)
  }
  // Pale studs guide along the platform, down the middle of an island or
  // between the doors and the row of columns.
  if(form.lane!==undefined&&form.laneFoot&&stairs&&posts){
    // A short path leaves the middle of the stairs and turns to the doors.
    const [foot,axis,span]=stairs,s=posts[1],turn=foot-.75-form.laneFoot,door=(s<0?right:left)+s*1.02
    const low=new T.Color(form.lane).multiplyScalar(.52),bars=[-.108,-.036,.036,.108]
    const strip=(u:number,v:number,from:number,to:number)=>b.sweep('base',u,v,[[from,f+.009],[to,f+.009]],low,1,4.2)
    const across=(d:number,from:number,to:number)=>{
      strip(d-.15,d+.15,from,to)
      for(const o of bars)b.sweep('base',d+o-.022,d+o+.022,[[from,f+.014],[to,f+.014]],form.lane!,1,4.2)
    }
    across(foot-.6,axis-span/2+.1,axis+span/2-.1)
    strip(turn+.15,foot-.75,axis-.15,axis+.15)
    for(const o of bars)b.sweep('base',turn+.15,foot-.75,[[axis+o-.022,f+.014],[axis+o+.022,f+.014]],form.lane,1,4.2)
    across(turn,Math.min(door,axis-.15),Math.max(door,axis+.15))
  }else if(form.lane!==undefined){
    const xs=posts?[posts[0]-posts[1]*form.laneGap]:form.laneSides?[left+form.laneSides,right-form.laneSides]:[(lo+hi)/2+(form.laneBeside??0)]
    // The path ends where the wall steps forward, unless photographs show it go on.
    const step=form.jut&&!form.laneOn&&stairs&&posts?stairs[0]+9.5-posts[1]*form.jut[0]:undefined
    const from=step!==undefined&&posts![1]>0?Math.max(a,step):a,to=step!==undefined&&posts![1]<0?Math.min(z,step):z
    // It breaks off at stairs that stand in its way.
    const cut=(x:number)=>stairs&&Math.abs(x-stairs[1])<stairs[2]/2+.25?[[from,Math.min(to,stairs[0]-1.4)],[Math.max(from,stairs[0]+10.2),to]]:[[from,to]]
    if(from<to)for(const x of xs)for(const [from,to] of form.laneBeside&&stairs?[[a+1.8,Math.min(z-1.8,stairs[0]-1.4)]].filter(([u,v])=>u<v):cut(x)){
      // Four raised bars to each tile, with dirt between them.
      b.sweep('base',from,to,[[x-.15,f+.009],[x+.15,f+.009]],new T.Color(form.lane).multiplyScalar(.52),1,4.2)
      for(const o of [-.108,-.036,.036,.108])b.sweep('base',from,to,[[x+o-.022,f+.014],[x+o+.022,f+.014]],form.lane,1,4.2)
    }
  }
  // Dark stone courses across the platform on the later extensions.
  // At Misa they come in pairs.
  if(form.cross!==undefined)for(let d=a+form.crossPitch/2;d<z-1;d+=form.crossPitch)for(const o of form.crossGap?[0,form.crossGap]:[0])
    b.sweep('paving',d+o-form.crossWidth/2,d+o+form.crossWidth/2,[[lo,f+.007],[hi,f+.007]],form.cross,finishPitch.paving,1.55)
  // A coloured course follows the platform and others cross it. With studs
  // the courses run in pairs, and polished squares mark where they meet.
  if(form.course!==undefined){
    const mid=(lo+hi)/2,w=form.stud===undefined?.2:.17,pair=form.stud===undefined?[0]:[-.52,.52]
    for(const x of pair)b.sweep('paving',a,z,[[mid+x-w,f+.006],[mid+x+w,f+.006]],form.course,finishPitch.paving,1.55)
    for(let d=a+4.6;d<z-2;d+=8.4)for(const o of pair){
      b.sweep('paving',d+o-w,d+o+w,[[lo,f+.009],[hi,f+.009]],form.course,finishPitch.paving,1.55)
      if(form.stud!==undefined)for(const x of pair)b.box('granite',d+o,mid+x,f+.004,2*w,.02,2*w,form.stud)
    }
  }else if(form.stud!==undefined&&form.studRows){
    // Single dark slabs alternate between two rows along the platform.
    for(let d=a+2.4,i=0;d<z-1;d+=2.4,i++)b.box('granite',d,(lo+hi)/2+(i%2?.6:-.6),f+.004,.6,.02,.6,form.stud)
  }else if(form.stud!==undefined)for(let d=a+4.6;d<z-2;d+=8.4)for(const u of [-.6,.6])for(const v of [-.6,.6])
    b.box('granite',d+u,(lo+hi)/2+v,f+.004,.4,.02,.4,form.stud)
  // Grey slabs barred with black lead up to the aisle side of the stairs.
  if(form.ladder!==undefined&&stairs&&posts&&stairs[1]>left&&stairs[1]<right){
    const [foot,x,width]=stairs,start=Math.max(a+1,foot-9.6),end=foot-1.4,e=x-posts[1]*width/2,w=Math.min(1.6,width)
    const mid=e+posts[1]*w/2
    b.sweep('paving',start,end,[[mid-w/2,f+.008],[mid+w/2,f+.008]],form.ladder,finishPitch.paving,1.55)
    for(let d=end-.15;d>start;d-=1.5)b.box('granite',d,mid,f+.004,w,.02,.3,0x3a3a3e)
  }
  // Broad dark slabs lie across the row of columns, three to each bay.
  // They reach further on the wall side. The widths are estimates.
  if(form.slabs!==undefined&&posts){
    const [x,s]=posts,u=Math.max(lo,Math.min(x-s*.62,x+s*1.25)),v=Math.min(hi,Math.max(x-s*.62,x+s*1.25)),mid=(a+z)/2,pitch=6.2/3
    for(let i=Math.ceil((a+.5-mid)/pitch);mid+i*pitch<z-.5;i++)
      b.box('granite',mid+i*pitch,(u+v)/2,f+.003,v-u,.02,pitch*.5,form.slabs)
  }
  // One course beside each row of doors, tied by a course between the columns.
  if(form.doorLines!==undefined){
    const w=(form.doorLineWidth??.4)/2
    for(const [x,s,wall] of [[left,1,inset[0]<1],[right,-1,inset[1]<1]] as const)
      if(!wall)b.sweep('paving',a,z,[[x+s*2.3-w,f+.005],[x+s*2.3+w,f+.005]],form.doorLines,finishPitch.paving,1.55)
    const c=(a+z)/2
    for(let d=c+3.1-Math.floor((c+2.1-a)/6.2)*6.2;d<z-1;d+=6.2)
      b.sweep('paving',d-w,d+w,[[lo,f+.007],[hi,f+.007]],form.doorLines,finishPitch.paving,1.55)
  }
  // Single dark stones, in two staggered rows along the walkway.
  if(form.dots!==undefined)for(const [x,s,wall] of [[left,1,inset[0]<1],[right,-1,inset[1]<1]] as const)
    if(!wall)for(let d=a+1.6,i=0;d<z-1;d+=1.6,i++){
      const at=x+s*(i%2?2.6:2.2)
      b.sweep('paving',d-.15,d+.15,[[at-.15,f+.005],[at+.15,f+.005]],form.dots,finishPitch.paving,1.55)
    }
  // Two rows of alternating dark stones along the wall.
  if(form.chequer!==undefined)for(const [x,s,wall] of [[left,1,inset[0]<1],[right,-1,inset[1]<1]] as const)
    if(wall)for(let d=a+.4,i=0;d<z-.8;d+=.4,i++){
      const at=x+s*(i%2?.6:.2)
      b.sweep('paving',d,d+.4,[[at-.2,f+.005],[at+.2,f+.005]],form.chequer,finishPitch.paving,1.55)
    }
  if(form.floor==='marble')b.sweep('wall-marble',a,z,[[lo,f+.006],[(left+right)/2,f+.006,1.1],[hi,f+.006]],0xd8d2cb,finishPitch['wall-marble'],1.55)
  // Granite with fine grain and faint joints.
  if(form.floor==='speckle')b.sweep('wall-speckle',a,z,[[lo,f+.006],[(left+right)/2,f+.006,1.1],[hi,f+.006]],form.stone??0xcfc8bb,finishPitch['wall-speckle'],1.55)
  if(form.floor==='grid'){
    // Black stone lines frame squares of pale paving.
    const dark=form.lines??0x2f2c2c,step=form.lines===undefined?2.4:1.5,w=.09,n=Math.max(1,Math.round((hi-lo)/step))
    for(let i=0;i<=n;i++){
      const x=Math.min(hi-w,Math.max(lo+w,lo+(hi-lo)*i/n))
      b.sweep('paving',a,z,[[x-w,f+.005],[x+w,f+.005]],dark,finishPitch.paving,1.55)
    }
    for(let d=a+step;d<z;d+=step)b.sweep('paving',d-w,d+w,[[lo,f+.007],[hi,f+.007]],dark,finishPitch.paving,1.55)
  }
  if(form.floor&&form.floor!=='marble'&&form.floor!=='speckle'&&form.floor!=='grid')b.sweep('floor-'+form.floor,a,z,[[left+inset[0],f+.006],[(left+right)/2,f+.006,1.1],[right-inset[1],f+.006]],0xffffff,floorPitch[form.floor],1.55,...origin(centre,floorPitch[form.floor]))
}

/** Wall across the tracks from an island: coloured foot, joints of the
 * panels, and the lining that leans over the track above the name band. */
export function formOuter(b:Batch,form:Form,a:number,z:number,x:number,s:number,f:number,y:number,tile:number){
  if(form.skirt!==undefined)b.sweep('base',a,z,[[x+s*.006,-.36,.5],[x+s*.006,.3],[x+s*.006,f+.72]],form.skirt,1,1.6)
  if(!form.outer)return
  const face=x+s*.009,joint=0x4e4d4a
  if(form.outer==='lines'){
    for(let h=.45;h<y-.2;h+=.32)if(h<3.2||h>3.55)b.sweep('base',a,z,[[face,h],[face,h+.014]],joint,1,8)
    return
  }
  const spring=3.72,line:ProfilePoint[]=[[face,.3],[face,3.26]],top:ProfilePoint[]=[]
  if(form.outer==='curve'){
    for(let i=0;i<=5;i++){
      const t=PI/2*i/5
      top.push([x+s*(.004+.95*(1-Math.cos(t))),spring+(y-spring)*Math.sin(t),.62-.24*Math.sin(t)])
    }
    b.sweep('base',a,z,top,form.outerTop??tile,1,4.2)
  }else top.push([x,spring],[x,y])
  for(let d=a+1.2;d<z;d+=1.4){
    b.sweep('base',d-.007,d+.007,line,joint)
    b.sweep('base',d-.007,d+.007,top.map(([u,h])=>[u+s*.006,h] as ProfilePoint),0x2f2e2c)
  }
}

/** At Ahyeon a boarded wall with three green bands closes the gap. */
function dividingWall(b:Batch,tone:number,green:number,a:number,z:number,x:number,top:number){
  const high=top+.4
  b.sweep('base',a,z,[[x-.15,-.41,.5],[x-.15,1.2,.8],[x-.15,2.8],[x-.15,high,.6],[x+.15,high,.6],[x+.15,2.8],[x+.15,1.2,.8],[x+.15,-.41,.5]],tone,1,3.2)
  for(const s of [-1,1]){
    const face=x+s*.154
    for(const [y,h] of [[1.12,.2],[2.42,.46],[3.74,.2]])b.sweep('base',a,z,[[face,y],[face,y+h]],green,1,3.2)
    for(let y=.3;y<high;y+=.3)b.sweep('base',a,z,[[face+s*.003,y],[face+s*.003,y+.016]],0x55513f,1,3.2)
  }
}

/** Columns standing between the two tracks, slimmer than the real ones
 * because the modelled tracks are only 3.86 m apart. */
export function formPiers(b:Batch,form:Form,a:number,z:number,d:number,gap:number,top:number,stop:Stop){
  if(form.pier===undefined)return
  if(form.pierShape==='wall')return dividingWall(b,form.pier,form.band??0x3f7f52,a,z,gap/2,top)
  // Line 2's piers are wide enough along the track to carry a name plate.
  const long=form.roundel?.96:.66
  const pitch=form.pierShape?6.3:5.6,x=gap/2,h=top+.42
  b.sweep('cement',a,z,[[x-.24,-.41],[x-.24,-.2],[x+.24,-.2],[x+.24,-.41]],0x7c7b77,2)
  if(form.pierWall!==undefined){
    // Two rows of panels up to the level of the platforms, under a coping.
    b.sweep('base',a,z,[[x-.13,-.2],[x-.13,1.62],[x+.13,1.62],[x+.13,-.2]],form.pierWall)
    b.sweep('steel',a,z,[[x-.17,1.6],[x-.17,1.68],[x+.17,1.68],[x+.17,1.6]],0x5d5f60)
    for(const o of [-1,1])b.sweep('steel',a,z,[[x+o*.134,.7],[x+o*.134,.73]],0x4d4f50)
  }
  for(let u=d+pitch/2-Math.floor((d+pitch/2-a-1)/pitch)*pitch;u<z-1;u+=pitch){
    if(form.pierShape)b.pole('base',u,x,top-h/2,.17,h,form.pier)
    else b.box('base',u,x,top-h/2,.34,h,long,form.pier)
    b.box('base',u,x,.02,.352,.44,form.pierShape?.352:long+.012,0x34332f)
    if(form.pierLow!==undefined)b.box('base',u,x,.72,.348,.96,long+.008,form.pierLow)
    if(form.roundel&&Math.round((u-d)/pitch-.5)%2===0)pierPlates(b,stop,u,x,.17,2.5,.86)
  }
}

/** Wall between the two tracks where each platform has a hall of its own.
 * Panels with pilasters, thin enough to clear both trains. */
export function formBetween(b:Batch,form:Form,a:number,z:number,d:number,gap:number,top:number){
  if(form.between===undefined)return
  const x=gap/2,tone=form.between,joint=0x4b5050
  for(const s of [-1,1]){
    const face=x+s*.13,near=x+s*.136
    b.sweep('base',a,z,[[face,-.41,.5],[face,.25,.7]],0x3a3d3e,1,1.6)
    b.sweep('base',a,z,[[face,.25,.7],[face,2.4,1],[face,3.55,.9],[face,top+.42,.5]],tone,1,3.2)
    for(const y of [1.45,3.55])b.sweep('base',a,z,[[near,y],[near,y+.016]],joint,1,8)
    // The band of the line crosses the pilasters.
    if(form.betweenBand!==undefined)b.sweep('base',a,z,[[x+s*.178,2.05],[x+s*.178,2.42]],form.betweenBand,1,4.2)
    for(let u=d-Math.floor((d-a-1)/1.2)*1.2;u<z;u+=1.2)b.sweep('base',u-.006,u+.006,[[near,.25],[near,top]],joint)
  }
  for(let u=d+3-Math.floor((d+2-a)/6)*6;u<z-1;u+=6)b.box('base',u,x,(top-.03)/2,.34,top+.79,.5,tone)
}

export type Spine={a:number,z:number,d:number,f:number,y:number,near:number,far:number,
  /** Ways through between the two platforms, where the stairs land. */
  open:readonly (readonly [number,number])[],bands:readonly (readonly [height:number,size:number,color:number])[],
  board?:{at:number,width:number,height:number,name:(back:boolean)=>string}}

/** Two platforms in separate tunnels, joined by cross passages. Panelled
 * walls stand back to back between them and bend over into the ceiling.
 * Ewha Womans University, Commons photographs of both platforms. */
export function formSpine(b:Batch,tone:number,r:Spine){
  const {a,z,f,y,near,far}=r,top=y+.04,radius=1.25,cuts=[...r.open].sort((p,q)=>p[0]-q[0])
  const spans:[number,number][]=[];let from=a+2.4
  for(const [u,v] of cuts){if(u-from>1)spans.push([from,u]);from=Math.max(from,v)}
  if(z-2.4-from>1)spans.push([from,z-2.4])
  for(const s of [-1,1]){
    const x=s<0?near:far
    const curve:ProfilePoint[]=[]
    for(let i=0;i<=8;i++){
      const t=i*PI/16
      curve.push([x+s*radius*(1-Math.cos(t)),top-radius+radius*Math.sin(t),1.12-.4*Math.sin(t)])
    }
    const skin:ProfilePoint[]=[[x,f,.5],[x,f+.9,.8],[x,f+1.6,1.05],...curve]
    for(const [u,v] of spans){
      b.sweep('base',u,v,skin,tone,1,4.7)
      b.sweep('paint',u,v,[[x+s*.012,f],[x+s*.012,f+.12]],0x2a2829)
      for(const [h,size,color] of r.bands)if(h>f+.2)b.sweep('paint',u,v,[[x+s*.014,h-size/2],[x+s*.014,h+size/2]],color)
      // Lime panels between the white ones, and an open joint at each.
      for(let d=r.d-Math.floor((r.d-u)/1.2)*1.2,i=Math.round((d-r.d)/1.2);d<v-.02;d+=1.2,i++){
        b.sweep('base',d-.006,d+.006,skin.map(([p,h])=>[p+s*.004,h-.004]),0x4b4c4a)
        if(((i%11)+11)%11===4&&d+1.2<v)b.sweep('base',d+.01,d+1.19,skin.map(([p,h,k])=>[p+s*.003,h-.003,k]),0xb7cd72,1,4.7)
      }
      for(const h of [f+.72,f+1.98])b.sweep('base',u,v,[[x+s*.005,h],[x+s*.005,h+.012]],0x4b4c4a)
      // The solid corner over the bend shows at the ways through.
      for(const d of [u,v])for(let i=1;i<curve.length;i++)
        b.quad('base',b.coord(d,x,top),b.coord(d,curve[i-1][0],curve[i-1][1]),b.coord(d,curve[i][0],curve[i][1]),b.coord(d,x,top),tone)
    }
    if(r.board)for(let d=r.d-Math.floor((r.d-a)/14.1)*14.1;d<z;d+=14.1){
      const half=r.board.width/2+.1
      if(spans.some(([u,v])=>d-half>u&&d+half<v))b.face(r.board.name(s<0),d,x+s*.05,r.board.at,r.board.width,r.board.height,s*HALF)
    }
  }
  for(const [u,v] of spans)for(const d of [u,v])
    b.box('base',d,(near+far)/2,(f+top)/2,far-near,top-f,.1,tone)
}
