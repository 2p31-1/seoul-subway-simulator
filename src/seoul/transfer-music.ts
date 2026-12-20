// Original transfer cues. Each row is an onset in twelfths of a bar,
// MIDI pitch, length in subdivisions and relative emphasis. The two
// arrangements leave space for the following PA voice.
type Note=[at:number,pitch:number,length:number,accent?:number]
const rail:Note[]=[
  [0,74,1.8],[1.87,76,.82,.8],[2.91,79,2.7],[5.73,81,.45,.65],[6.09,79,1.65],
  [7.88,76,.91,.78],[8.97,74,2.5],[11.08,71,.76,.8],
  [12,69,2.7],[15.1,71,1.7],[17,74,.86],[18,76,3.2],[21.3,74,2.34],
  [24,79,2.6],[26.8,81,1.02,.67],[28.1,83,1.72],[30.2,79,2.4],[33,76,2.85],
  [36,74,1.9],[38,71,.8],[39,69,2.8],[42,74,4.5],
]
const metro:Note[]=[
  [0,69,1.28],[1.5,72,1.26,.87],[3,77,2.35],[5.55,79,.44,.65],[6,77,2.73],
  [9,74,1.25],[10.5,72,1.16,.78],
  [12,69,3],[15,65,2.67,.81],[18,67,1.24],[19.5,69,1.27],[21,72,2.79],
  [24,77,3.65],[28.5,79,1.27],[30,81,2.26],[33,77,2.86],
  [36,74,2.4],[39,72,1.22],[40.5,69,1.22],[42,65,4.5],
]

// Earlier operator cues, from the public-domain Mutopia engravings of the
// scores (no recording). Onsets and lengths are in sixteenths, played
// lengths shortened for detached and staccato bowing. Vivaldi, L'estro
// armonico Op. 3 No. 6 RV 356, I. Allegro, upbeat and bars 1–4 (Seoul
// Metropolitan Rapid Transit Lines 5–8, Incheon Line 1). Mozart, Eine kleine
// Nachtmusik K. 525, III. Menuetto, upbeat and bars 1–6 (Seoul Metro and
// KORAIL Lines 1, 3 and 4 before 2009–2010).
const vivaldiViolin:Note[]=[
  [0,76,1.5,0.8],[2,81,1.5],[4,81,1.5,0.8],[6,81,1.5,0.9],[8,81,1.5,0.8],[10,81,1.5,0.9],[12,84,0.95,0.8],[13,83,0.95,0.8],
  [14,81,1.5,0.9],[16,84,0.95,0.8],[17,83,0.95,0.8],[18,81,1.5],[20,84,0.95,0.8],[21,83,0.95,0.8],[22,81,1.5,0.9],[24,79,0.95,0.8],
  [25,77,0.95,0.8],[26,76,1.5,0.9],[28,74,0.95,0.8],[29,72,0.95,0.8],[30,71,1.5,0.9],[32,76,1.5,0.8],[34,72,1.5],[36,69,1.5,0.8],
  [38,69,1.5,0.9],[40,81,1.5,0.8],[42,81,1.5,0.9],[44,81,1.5,0.8],[46,81,1.5,0.9],[48,81,1.5,0.8],[50,81,0.95],[51,79,0.95,0.8],
  [52,77,0.95,0.8],[53,76,0.95,0.8],
]
const vivaldiViola:Note[]=[
  [8,76,1.5,0.8],[10,72,1.5,0.9],[12,69,1.5,0.8],[16,76,1.5,0.8],[18,72,1.5],[20,69,1.5,0.8],[24,72,1.5,0.8],[26,69,1.5,0.9],
  [28,64,1.5,0.8],[32,68,1.5,0.8],[34,64,1.5],[36,60,1.5,0.8],[40,69,1.5,0.8],[42,73,1.5,0.9],[44,76,1.5,0.8],[48,64,1.5,0.8],
  [50,65,1.5],[52,69,1.5,0.8],
]
const vivaldiCello:Note[]=[
  [4,57,1.5,0.8],[6,60,1.5,0.9],[8,57,1.5,0.8],[12,57,1.5,0.8],[14,60,1.5,0.9],[16,57,1.5,0.8],[20,57,1.5,0.8],[22,60,1.5,0.9],
  [24,57,1.5,0.8],[28,57,1.5,0.8],[30,56,1.5,0.9],[32,52,1.5,0.8],[34,45,1.5],[36,57,1.5,0.8],[38,60,1.5,0.9],[40,57,1.5,0.8],
  [44,61,1.5,0.8],[46,49,1.5,0.9],[48,45,1.5,0.8],[52,62,1.5,0.8],
]
const mozartViolin:Note[]=[
  [0,74,2.4,0.9],[4,79,2.4],[8,81,2.4,0.9],[12,83,2.4,0.9],[16,84,7.6],[24,81,2.4,0.9],[28,83,2.4],[32,79,2.4,0.9],
  [36,81,2.4,0.9],[40,78,2.4],[44,76,2.1,0.9],[46,74,2.1,0.8],[48,76,2.1,0.9],[50,78,2.1,0.8],[52,79,2.4],[56,81,2.4,0.9],
  [60,83,2.4,0.9],[64,84,2.4],[68,81,2.1,0.9],[70,79,1,0.8],[71,81,1,0.8],[72,83,2.4,0.9],[76,78,2.1],
]
const mozartSecond:Note[]=[
  [0,62,2.4,0.9],[4,67,2.4],[8,69,2.4,0.9],[12,71,2.4,0.9],[16,72,7.6],[24,69,2.4,0.9],[28,71,2.4],[32,67,2.4,0.9],
  [36,69,2.4,0.9],[40,66,2.4],[44,64,2.1,0.9],[46,62,2.1,0.8],[48,64,2.1,0.9],[50,66,2.1,0.8],[52,67,2.4],[56,69,2.4,0.9],
  [60,71,2.4,0.9],[64,72,2.4],[68,78,2.1,0.9],[70,76,1,0.8],[71,78,1,0.8],[72,79,2.4,0.9],[76,71,2.1],
]
const mozartViola:Note[]=[
  [4,71,2.4],[8,66,2.4,0.9],[12,67,2.4,0.9],[16,69,2.4],[20,64,2.4,0.9],[24,66,2.4,0.9],[28,67,2.4],[32,64,2.4,0.9],
  [36,61,2.4,0.9],[40,62,2.1],[42,69,2.1,0.8],[44,67,2.1,0.9],[46,66,2.1,0.8],[48,67,2.1,0.9],[50,69,2.1,0.8],[52,71,2.4],
  [56,72,2.4,0.9],[60,71,2.1,0.9],[62,67,2.1,0.8],[64,66,2.4],[68,72,2.4,0.9],[72,71,2.4,0.9],
]
const mozartCello:Note[]=[
  [4,59,2.4],[8,54,2.4,0.9],[12,55,2.4,0.9],[16,57,2.4],[20,52,2.4,0.9],[24,54,2.4,0.9],[28,55,2.4],[32,52,2.4,0.9],
  [36,49,2.4,0.9],[40,50,2.4],[44,62,2.4,0.9],[48,60,2.4,0.9],[52,59,2.4],[56,54,2.4,0.9],[60,55,2.4,0.9],[64,57,2.4],
  [68,50,2.4,0.9],[72,55,2.4,0.9],[76,52,2.4],
]

export type TransferPiece='metro'|'rail'|'vivaldi'|'mozart'
export type TransferTune='original'|'classic'
// The classical option follows the operator of the line in the 2000s and
// falls back to the Mozart cue elsewhere.
export function transferPiece(tune:TransferTune|undefined,korail:boolean,line=''):TransferPiece{
  if(tune!=='classic')return korail?'rail':'metro'
  return /^K[5-8a]/.test(line)?'vivaldi':'mozart'
}

// A small bank of harmonic spectra. Read the same phase from a bright
// and a pure table so that the upper partials die away after a pluck.
const sampleRate=24000
const tempoFor=(rate:number)=>Math.min(1.55,Math.max(1,rate||1))
const leadBeats=(rate:number)=>rate>=4?8.4:rate>=2?13.2:20.4
export const transferLead=(rate:number)=>leadBeats(rate)/(6*tempoFor(rate))
const size=4096
function table(partials:number[]){
  const samples=new Float32Array(size)
  for(let i=0;i<size;i++){
    const phase=2*Math.PI*i/size
    for(let h=0;h<partials.length;h++)samples[i]+=partials[h]*Math.sin((h+1)*phase)
  }
  return samples
}
const sine=table([1])
const timbres={
  gayageum:table([1,.58,.34,.11,.21,.16,.064,.04]),
  yanggeum:table([1,.27,.14,.32,.15,.06,.12]),
  daegeum:table([1,.21,.28,.1,.06,.09]),
  sogeum:table([1,.12,.18,.045]),
  piri:table([.78,.52,.63,.16,.23,.08,.11]),
  haegeum:table([.86,.36,.43,.3,.1,.18,.1,.07]),
  violin:table([1,.72,.55,.42,.36,.27,.2,.16,.12,.09,.07]),
  viola:table([1,.78,.5,.38,.28,.2,.14,.1,.07]),
  cello:table([1,.85,.62,.4,.3,.22,.15,.1,.07]),
}
type Instrument=keyof typeof timbres

// Render at a fixed pitch, changing note spacing rather than playbackRate.
// Cache the short stereo buffer, so a busy interchange uses one live source.
function arrange(ctx:AudioContext,piece:TransferPiece,tempo:number,lead:number){
  const korail=piece==='rail'
  const tick=sampleRate/(6*tempo)
  const frames=Math.round(48*tick)
  const dry=new Float32Array(frames)
  let seed={rail:149,metro:811,vivaldi:1741,mozart:1791}[piece]
  const noise=()=>((seed=Math.imul(seed,1664525)+1013904223|0)/2147483648)
  function play(instrument:Instrument,at:number,pitch:number,length:number,level:number){
    const tone=timbres[instrument]
    const silk=instrument==='gayageum',metal=instrument==='yanggeum'
    const pluck=silk||metal
    const breath=instrument==='daegeum'||instrument==='sogeum'
    const bowed=instrument==='violin'||instrument==='viola'||instrument==='cello'
    const start=Math.round(at*tick)
    const n=Math.min(frames-start,Math.round(length*tick))
    const frequency=440*2**((pitch-69)/12)
    const increment=frequency*size/sampleRate
    const attack=Math.min(n*.23,sampleRate*(pluck?.002:breath?.039:.022))
    const release=Math.min(n*.32,sampleRate*(pluck?.11:.059))
    const wobble=(4.8+noise()*.4)*size/sampleRate
    const decay=Math.exp(-(silk?4.9:metal?3.1:.46)/sampleRate)
    const damp=Math.exp(-(pluck?8.3:1.2)/sampleRate)
    const slide=Math.exp(-39/sampleRate)
    let phase=0,paired=0,previous=0,body=1,edge=1,transient=1
    for(let j=0;j<n;j++){
      // Downward finger pressure and release on the silk string, upward
      // scoops on the reeds, and delayed vibrato on the longer notes.
      const vibrato=sine[Math.floor(j*wobble)&(size-1)]*Math.min(1,j/(sampleRate*.22))
      const bend=metal?0:silk?.023*transient+.012*vibrato:bowed?.0045*vibrato:-.029*transient+.008*vibrato
      phase+=increment*(1+bend)
      const index=Math.floor(phase)&(size-1)
      const bright=pluck?edge:.78+.22*edge
      let note=sine[index]+(tone[index]-sine[index])*bright
      if(metal){
        paired+=increment*1.0038
        note=.69*note+.31*sine[Math.floor(paired)&(size-1)]
      }
      const air=noise()
      note+=(air-previous)*((breath?.039:.008)+(pluck?.18:.06)*transient)
      previous=air
      const envelope=Math.min(1,j/attack,(n-j)/release)*body
      dry[start+j]+=note*level*envelope
      transient*=slide;edge*=damp;body*=decay
    }
  }
  // A small string section: doubled first violins, viola and cello, with
  // the bass an octave lower.
  const bow=(instrument:Instrument,notes:Note[],unit:number,level:number,octave=0,offset=0)=>{
    for(const [at,pitch,len,accent=1] of notes)play(instrument,at*unit+offset,pitch+octave,len*unit,accent*level)
  }
  if(piece==='vivaldi'){
    // Allegro: a sixteenth is .9 of a tick, crotchet about 100.
    const unit=.9
    bow('violin',vivaldiViolin,unit,.42)
    bow('violin',vivaldiViolin,unit,.3,.06,.04)
    bow('viola',vivaldiViola,unit,.26)
    bow('cello',vivaldiCello,unit,.34)
    bow('cello',vivaldiCello,unit,.18,-12,.02)
  }else if(piece==='mozart'){
    // Allegretto: a sixteenth is .625 of a tick, crotchet 144.
    const unit=.625
    bow('violin',mozartViolin,unit,.42)
    bow('violin',mozartSecond,unit,.3)
    bow('viola',mozartViola,unit,.24)
    bow('cello',mozartCello,unit,.32)
    bow('cello',mozartCello,unit,.15,-12,.02)
  }else if(korail){
    // Jajinmori: four groups of three, punctuated by the higher drum head.
    for(const [at,pitch,len,accent=1] of rail){
      play('daegeum',at,pitch,len,accent*.56)
      if(len>1)play('piri',at+.045,pitch-.045,len*.9,accent*.24)
      play('gayageum',at,pitch-12,Math.min(4,len+1.7),accent*.52)
    }
    for(const [at,pitch] of [[0,55],[6,57],[12,62],[18,59],[24,55],[30,59],[36,57],[42,50]])
      play('haegeum',at+.12,pitch,5.6,.21)
    for(let bar=0;bar<48;bar+=12){
      for(const pulse of [0,3,6,8,9,11]){
        const low=pulse===0||pulse===6,start=Math.round((bar+pulse)*tick)
        const n=Math.min(frames-start,low?5300:2100)
        let phase=0
        for(let i=0;i<n;i++){
          const t=i/sampleRate
          phase+=(low?121:303)*(1+.54*Math.exp(-t*45))*size/sampleRate
          const skin=sine[Math.floor(phase)&(size-1)]*Math.exp(-t*(low?22:54))
          dry[start+i]+=(skin+noise()*.77*Math.exp(-t*100))*(low?.25:.11)*Math.min(1,t*450)
        }
      }
    }
  }else{
    // Daegeum carries the sustained melody above the initial string attack.
    // A quiet high flute answers the longest notes.
    for(const [at,pitch,len,accent=1] of metro){
      play('gayageum',at,pitch,len+1.8,accent*.62)
      play('daegeum',at+.07,pitch-.04,len,accent*.57)
      if(len>2)play('sogeum',at+.21,pitch+12,len-.23,accent*.13)
    }
    for(const [at,pitch] of [[0,53],[6,60],[12,57],[18,55],[24,53],[30,57],[36,60],[42,53]]){
      play('haegeum',at+.11,pitch,5.66,.18)
      play('yanggeum',at,pitch+12,3.81,.34)
      play('yanggeum',at+2.94,pitch+19,2.8,.24)
    }
  }

  // A short pair of diffuse reflections and a gentle PA bandwidth limit.
  // Duck just before the scheduled voice. Fade out the final chord.
  const buffer=ctx.createBuffer(2,frames,sampleRate)
  for(let channel=0;channel<2;channel++){
    const out=buffer.getChannelData(channel)
    const early=channel?393:276,late=channel?937:1101
    let room=0,low=0,speaker=0
    for(let i=0;i<frames;i++){
      room=.36*room+.64*((dry[i-early]||0)*.15+(dry[i-late]||0)*.105+(dry[i-2*late]||0)*.059)
      const signal=dry[i]+room
      low+=.033*(signal-low)
      speaker+=.77*(signal-low-speaker)
      const beat=i/tick
      const duck=1-.78*Math.min(1,Math.max(0,(beat-lead+2.4)/2.4))
      const tail=Math.min(1,(48-beat)/8)
      out[i]=.34*Math.tanh(speaker*.79)*duck*tail*tail
    }
  }
  return buffer
}

const cues=new WeakMap<AudioContext,Map<string,AudioBuffer>>()
export function transferMusic(ctx:AudioContext,cue:boolean|TransferPiece,volume:number,rate:number){
  if(!(volume>0)||ctx.state==='closed')return Object.assign(()=>{},{setVolume(_level:number){}})
  const piece:TransferPiece=typeof cue==='boolean'?cue?'rail':'metro':cue
  const tempo=tempoFor(rate),lead=leadBeats(rate)
  const key=piece+'/'+tempo+'/'+lead
  let cache=cues.get(ctx)
  if(!cache){cache=new Map();cues.set(ctx,cache)}
  let buffer=cache.get(key)
  if(!buffer){
    buffer=arrange(ctx,piece,tempo,lead)
    if(cache.size>=12)cache.clear()
    cache.set(key,buffer)
  }
  const player=ctx.createBufferSource(),gain=ctx.createGain()
  player.buffer=buffer
  gain.gain.value=Math.min(1,volume)
  player.connect(gain);gain.connect(ctx.destination)
  let stopped=false
  player.onended=()=>{
    stopped=true
    player.disconnect();gain.disconnect()
  }
  player.start()
  const stop=()=>{
    if(stopped||ctx.state==='closed')return
    stopped=true
    const t=ctx.currentTime
    gain.gain.cancelScheduledValues?.(t)
    gain.gain.setValueAtTime(gain.gain.value,t)
    gain.gain.linearRampToValueAtTime(0,t+.018)
    player.stop(t+.02)
  }
  return Object.assign(stop,{setVolume(level:number){
    if(stopped||ctx.state==='closed')return
    gain.gain.setTargetAtTime(Math.min(1,Math.max(0,level)),ctx.currentTime,.012)
  }})
}
