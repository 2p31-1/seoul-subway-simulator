import {StationPA} from './seoul/announcement.ts'
import type { Line } from './lines.ts'
import type { Simulation, EventName } from './simulation.ts'
import {compressorCar} from './seoul/brake-blend.ts'
import {turnoutsBetween} from './seoul/turnouts.ts'

type Listener = 'cab' | 'passenger' | 'window' | 'exterior' | 'front'
type Command = ReturnType<typeof acousticFrame> | { type:'event'; name:EventName; at:number; side:number } | { type:'dispose' } | { type:'rewind'; at:number }
type Fallback = {
  receive:(command:Command)=>void
  render:(left:Float32Array, right:Float32Array, offset:number, size:number)=>void
}

// The simulation tracks the centre of the whole formation. Position acoustic
// changes at the selected car, particularly when passing a tunnel portal.
export function acousticFrame(sim:Simulation, camera:Listener, paused:boolean, volume:number, rate:number,
  car = 0, passing = Infinity, after = 0, quiet = false) {
  const { course } = sim
  const index = Math.max(0, Math.min(car, (course.line.train.count ?? 1)-1))
  const centre = sim.position + course.halfTrain - course.lengthOfCar * (index+.5)
  const ear = centre + (camera === 'cab' || camera === 'front' ? course.lengthOfCar * .4
    : camera === 'window' ? -(course.line.train.doors.at(-1) ?? 0) : 0)
  const nearest = course.nearest(ear)
  const clearance = Math.abs(ear - nearest.d) - nearest.half
  const station = Math.max(0, Math.min(1, (25 - clearance) / 36))
  const curve = (course.curvature(centre - 5) + 2 * course.curvature(centre) + course.curvature(centre + 5)) * .25
  const drive = sim.phase === 'driving' && sim.mode === 'drive'
  const traction = Math.max(0, drive ? sim.notch / 5 : sim.accel * 3.6 / course.line.accel)
  const braking = Math.max(0, drive ? -sim.notch / 8 : -sim.accel * 3.6 / course.line.brake)
  const blend = sim.brakes
  const listener = blend?.cars?.[index]
  // The nearest car with an air compressor, seen from the listener.
  let pumpAt = Infinity
  const count = course.line.train.count ?? 1
  for (let i = 0; blend && i < count; i++) if (compressorCar(count,i)) {
    const at = sim.position + course.halfTrain - course.lengthOfCar * (i+.5) - ear
    if (Math.abs(at) < Math.abs(pumpAt)) pumpAt = at
  }
  // Gravity can accelerate a coasting train. On Seoul services, use the
  // actual power command and brake blend, including ATO and neutral sections.
  const powered = sim.phase === 'driving' && !sim.autoBraking && !sim.changeover?.tractionBlocked
  return {
    type:'frame' as const, at:sim.elapsed, speed:sim.speed, position:centre, camera,
    half:course.halfTrain, earOffset:ear - sim.position, passing,
    rate, paused, volume, station, tunnel:Number(course.tunnel(ear)), curve,
    power:blend ? (powered ? Math.max(0,sim.notch/5) : 0) : Math.min(1,traction),
    brake:blend ? blend.regen + blend.air : Math.min(1.3, Math.max(braking, sim.autoBraking ? -sim.accel : 0)),
    regen:blend?.regen, air:blend?.air, cutOut:blend?.cutOut,
    pump:blend?.compressor, pumpAt,
    // As far as the axles heard at this car can get before the next frame.
    turnouts:turnoutsBetween(course, centre-40, centre+50),
    carIndex:index, motor:listener?.motor, cylinder:listener?.bc,
    side:course.doorSide(nearest), doors:sim.doors, drive, notch:sim.notch,
    derailment:sim.derailment && {...sim.derailment},
    // Seconds since a derailed train came to rest, and the setting for less.
    after, quiet,
  }
}

const workletModules = new WeakMap<BaseAudioContext, Promise<void>>()
const moduleUrl = './audio/rail.js'

/** One mixer per ride. Context ownership remains with the game. */
export class RailAudio {
  private ctx?:AudioContext
  private line:Line
  private pa?:StationPA
  private connected?:AudioWorkletNode | ScriptProcessorNode
  private post?: (msg:Command)=>void
  private readonly abort = new AbortController()
  private pending?:Promise<void>
  private latest?:ReturnType<typeof acousticFrame>
  private cues:Command[]=[]

  constructor(context:AudioContext | undefined, line:Line) {
    this.ctx = context
    this.line = line
    if(context&&line.code?.startsWith('K'))this.pa=new StationPA(context)
  }
  /** Whether announcements are also written, see StationPA. */
  set captions(on:boolean | undefined) { if (this.pa) this.pa.captions = on }
  get ready() { return !!this.connected }
  /** Earlier classical transfer cues, from the next announcement. */
  set oldChime(on:boolean) { if (this.pa) this.pa.tune = on ? 'classic' : 'original' }
  init():Promise<void> {
    return this.pending ??= this.start().catch(error => {
      if (!this.abort.signal.aborted) console.warn('列車の音声を初期化できませんでした', error)
    })
  }
  private async start() {
    const ctx = this.ctx
    if (!ctx || this.abort.signal.aborted || ctx.state === 'closed') return
    const signal = this.abort.signal
    const load = async (file:string) => {
      const response = await fetch('./audio/' + file, { signal })
      if (!response.ok) throw Error(file + ' HTTP ' + response.status)
      return response
    }
    const [index, pcm] = await Promise.all([
      load('regions.json').then(r=>r.json()), load('field.wav').then(r=>r.arrayBuffer()),
    ])
    if (signal.aborted) return
    const { code, length, number } = this.line.train
    const config = { code, length, number, index, pcm }
    if (ctx.audioWorklet && typeof AudioWorkletNode !== 'undefined') {
      try {
        let loaded = workletModules.get(ctx)
        if (!loaded) {
          loaded = ctx.audioWorklet.addModule(moduleUrl)
          workletModules.set(ctx, loaded)
        }
        await loaded
        if (signal.aborted) return
        const node = new AudioWorkletNode(ctx, 'tokyo-rail', {
          numberOfInputs:0, numberOfOutputs:1, outputChannelCount:[2],
          processorOptions:{ code, length, number },
        })
        node.port.postMessage({ type:'bank', index, pcm }, [pcm])
        this.connected = node
        this.post = msg => node.port.postMessage(msg)
      } catch (error) {
        if (signal.aborted) return
        console.warn('AudioWorklet を使用できないため互換モードに切り替えます', error)
      }
    }
    if (!this.connected) {
      // For browsers without AudioWorklet, run exactly the same DSP at a
      // larger buffer size. No alternate set of sounds or third-party URL.
      // Use a full URL so Vite does not append ?import to a public asset.
      const { RailMixer } = await import(/* @vite-ignore */ new URL(moduleUrl,location.href).href)
      if (signal.aborted) return
      const engine:Fallback = new RailMixer(ctx.sampleRate, config)
      const node = ctx.createScriptProcessor(2048, 0, 2)
      node.onaudioprocess = event => {
        const left = event.outputBuffer.getChannelData(0), right = event.outputBuffer.getChannelData(1)
        for (let i = 0; i < left.length; i += 128) engine.render(left, right, i, 128)
      }
      this.connected = node
      this.post = msg => engine.receive(msg)
    }
    if (this.latest) this.post!(this.latest)
    for (const cue of this.cues) this.post!(cue)
    this.cues.length = 0
    this.connected.connect(ctx.destination)
  }
  update(sim:Simulation, camera:Listener, paused:boolean, volume:number, rate:number, car = 0, passing = Infinity, after = 0, quiet = false) {
    if (!this.ctx || this.abort.signal.aborted) return
    this.pa?.setVolume(paused||sim.derailment?0:volume)
    this.latest = acousticFrame(sim, camera, paused, volume, rate, car, passing, after, quiet)
    this.post?.(this.latest)
  }
  /** Forget the derailment. The clock goes back with the train. */
  rewind(sim:Simulation) {
    this.cues.length = 0
    this.latest = undefined
    this.post?.({ type:'rewind', at:sim.elapsed })
  }
  event(name:EventName, sim:Simulation) {
    if (!this.ctx || this.abort.signal.aborted) return
    if(name==='derail'){
      this.pa?.stop()
      this.cues.length=0
      // Deliver the first impact immediately, before rendering the next
      // scene. The simulation returns to 1x at the start of this sequence.
      const frame=this.latest
      if(frame)this.update(sim,frame.camera,frame.paused,frame.volume,1,frame.carIndex,Infinity,0,frame.quiet)
      return
    }
    if(sim.derailment)return
    if(name!=='buzzer'&&this.latest&&!this.latest.paused)this.pa?.say(name,sim,this.latest.volume,this.latest.rate)
    const msg:Command = { type:'event', name, at:sim.elapsed, side:sim.course.doorSide(sim.current) }
    if (this.post) this.post(msg)
    else if (this.cues.length < 12) this.cues.push(msg)
  }
  dispose() {
    if (this.abort.signal.aborted) return
    this.pa?.stop()
    this.abort.abort()
    this.post?.({ type:'dispose' })
    if (this.connected && 'onaudioprocess' in this.connected) this.connected.onaudioprocess = null
    if (this.connected && 'port' in this.connected) this.connected.port.close()
    this.connected?.disconnect()
    this.connected = undefined
    this.post = undefined
    this.ctx = undefined
    this.cues.length = 0
  }
}
