import type {Track} from '../course.ts'
import type {Dir,Line} from '../lines.ts'
import type {Database} from './network.ts'
import type {Booking} from './service.ts'

// In the K1 timetable index 44 is Guro. Include only locals working
// to/from the west. A Yongsan shuttle also has Guro as its terminus.
export function guroLocal(booking?:Booking){
  if(!booking)return false
  const [,type,key,dir,rows]=booking.run
  return key==='K1'&&type==='일반'&&(dir===1?rows[0]:rows.at(-1))?.[0]===44
}

// The centre pair runs through both Guil and Gaebong without a crossover
// between them. Join the local routes at the Oryu-dong end of Gaebong
// using the two diagonals of OSM 311725643 and 311725653.
export function guroAlignment(base:Database[string]){
  const gaebong=base.stops.findIndex(([code])=>code==='143')
  function merge(legs:typeof base.forward,back:boolean){
    const [first,fast]=base.fast![back?1:0]
    const j=back?legs.length-gaebong-1:gaebong
    const local=legs[j].filter(([x])=>x < -11377)
    const express=fast[j-first].filter(([x])=>x > -11377)
    const result=legs.slice()
    if(back){
      result.splice(j+1,first+fast.length-j-1,...fast.slice(j-first+1))
      result[j]=[...local,[-11377.2,7832.1],...express]
    }else{
      result.splice(first,j-first,...fast.slice(0,j-first))
      result[j]=[...express,[-11374.7,7840.2],...local]
    }
    return result
  }
  return {...base,forward:merge(base.forward,false),back:merge(base.back,true)}
}

// OSM layer tags establish the order of the crossings. Deck elevations,
// vertical curves and approach lengths are estimates in game coordinates.
const low=17.5,high=26.3
export function fitGuroProfile(line:Line,dir:Dir,stops:Track['stops'],profile:Track['profile'],fast:boolean,type?:string){
  const at=(code:string)=>stops.find(s=>line.stops[s.i].code===code)
  const guro=at('141')
  if(!guro)return
  const guil=at('142'),shuttle=line.code==='K1G',main=type==='서울 급행'
  const inner=type==='일반·급행선'||type==='구로 착발'||!!guil&&fast
  const down=dir===1
  // OSM 311747051/052/054/055/057. The four-car Gwangmyeong markers
  // sit closer to the south end than the long-formation stop positions.
  const face=shuttle?(down?9:5):inner?(down?8:6):guil?(down?4:2):(down?3:1)
  guro.platform=main?undefined:String(face)
  guro.side=face%2?dir:down?-1:1
  guro.layout=face===1?'side':'island'
  guro.width=face===1?5.8:7.2
  if(shuttle)guro.reach=[168,42]
  const set=(d:number,y:number)=>{profile.find(p=>p[0]===d)![1]=y}
  const point=(u:number,y:number)=>profile.push([guro.d+dir*u,y,0])
  set(guro.d,21.9)

  if(guil){
    // On the Anyangcheon crossing only the Incheon-bound local climbs
    // from way 314992663 onto 311725617. The three lower tracks use
    // 311725670, 311725620 and 311725621. Heights are shared both ways.
    const upper=down&&!inner
    guil.platform=String(inner?(down?3:2):upper?4:1)
    guil.side=inner?1:-1
    guil.siding=inner?'bypass':'through'
    guil.layout=inner?'island':'side'
    const deck=upper?high:low
    point(345,low)
    if(upper){
      point(620,low)
      point(1000,high)
    }
    set(guil.d,deck)
    profile.push([guil.d+dir*500,deck,0])
  }else if(main){
    // The through mains cross under both outbound viaducts.
    point(400,low)
    point(970,low)
    point(1450,20.5)
  }else if(inner){
    // Yongsan–Guro short workings share the inner Gyeongin lead right
    // through the station, even when listed under K1S and K1D.
    point(345,low)
    point(620,low)
  }else if(down){
    // 311725666 spans both Gyeongin pairs. The Gwangmyeong road
    // 311747037 joins it south of the flyover, from a different marker.
    if(shuttle){
      point(447,20.5)
      point(745,high)
    }else{
      point(345,high)
      point(550,high)
      point(780,28)
      point(835,28)
    }
    point(shuttle?1353:1462,high)
    profile.push([at('P142')!.d-dir*400,20.5,0])
  }else{
    // 311725637 descends after crossing the Gyeongin express pair to
    // pass underneath 311725666, while 311725639 stays up much longer.
    if(shuttle){
      point(300,high)
      point(410,high)
      point(710,19.2)
      point(755,19.2)
    }else{
      point(345,high)
      point(865,high)
    }
    point(shuttle?1060:1148,20.5)
  }
  profile.sort((a,b)=>a[0]-b[0])
}
