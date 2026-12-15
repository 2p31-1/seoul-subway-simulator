import type {Course} from '../course.ts'

type Power='AC'|'DC'
type Signal='ATS'|'ATC'
type Section={start:number;end:number;location:string;power?:Power;signal?:Signal}
export const changeoverWarning=350

/** Directional distances use the formation centre. See docs/seoul-changeover.md. */
export function changeoverSections(course:Course):Section[]{
  const sections:Section[]=[]
  if(!course.stations.length)return sections
  const fourth=course.line.code==='K4'
  if(!fourth&&!/^K1[SD]?$/.test(course.line.code))return sections
  const forward=course.dir===1
  function gap(a:string,b:string,power:Power){
    const from=forward?a:b,to=forward?b:a
    const first=course.stations.find(st=>st.stop.name===from)
    if(!first)return
    const second=course.stations[first.index+1]
    if(second?.stop.name!==to)return
    const centre=(first.d+second.d)/2
    sections.push({start:centre-33,end:centre+33,location:from+'–'+to,power})
  }
  if(fourth){
    gap('남태령','선바위',forward?'AC':'DC')
    const station=course.stations.find(st=>st.stop.name==='금정')
    if(station)sections.push({start:station.d,end:station.d,location:'금정',signal:forward?'ATS':'ATC'})
  }else{
    gap('회기','청량리',forward?'DC':'AC')
    gap('서울역','남영',forward?'AC':'DC')
  }
  return sections.sort((a,b)=>a.start-b.start)
}

export class ChangeoverState {
  power:Power
  signal:Signal
  automatic=false
  neutral=false
  tractionBlocked=false
  distance=Infinity
  location=''
  notice=''
  private sections:Section[]
  private next=0
  private active?:Section

  constructor(course:Course,position:number,final:number,automatic:boolean){
    const fourth=course.line.code==='K4'
    this.power=fourth&&course.dir===1?'DC':'AC'
    this.signal=fourth&&course.dir===1?'ATC':'ATS'
    this.sections=changeoverSections(course).filter(s=>s.start<final)
    // Starting at an intermediate station uses the outgoing equipment.
    for(const section of this.sections){
      if(section.end>position)break
      this.power=section.power??this.power
      this.signal=section.signal??this.signal
      this.next++
    }
    this.update(position,automatic)
  }

  get requiredPower(){return this.active?.power??this.power}
  get requiredSignal(){return this.active?.signal??this.signal}
  get canSwitchPower(){return !this.automatic&&this.requiredPower!==this.power}
  get canSwitchSignal(){return !this.automatic&&this.requiredSignal!==this.signal}

  update(position:number,automatic:boolean){
    this.automatic=automatic
    const section=this.sections[this.next]
    if(!section||position<section.start-changeoverWarning)return
    this.active=section
    this.location=section.location
    this.neutral=position>=section.start&&position<section.end
    this.distance=Math.max(0,(this.neutral?section.end:section.start)-position)
    if(automatic&&position>=section.start){
      this.power=this.requiredPower
      this.signal=this.requiredSignal
    }
    const pending=this.power!==this.requiredPower||this.signal!==this.requiredSignal
    const target=section.power??section.signal
    this.tractionBlocked=this.neutral||position>=section.end&&pending
    if(this.neutral){
      this.notice=pending?'절연구간 · '+target+' 전환':'절연구간 · 타행'
    }else if(position<section.start){
      const label=section.power?'절연구간 예고':'신호 전환 예고'
      this.notice=label+' · '+target+(automatic?' 자동':pending?' 전환':' 예약')
    }else if(pending){
      this.notice=target+' 전환 필요'
    }else{
      this.next++
      this.active=undefined
      this.distance=Infinity
      this.location=this.notice=''
    }
  }
}
