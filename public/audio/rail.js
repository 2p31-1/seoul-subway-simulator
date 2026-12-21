// Shared by the AudioWorklet, compatibility playback and offline audition.
// Korean sound references are in docs/seoul-audio.md and docs/traction.md.

// Sound-design parameters by fleet: effective rolling diameter, gear ratio,
// electrical cycles/rev, two inverter bands, transition speed, mechanical
// level, door chime pitch. These approximate timbre, not inverter schematics.
const STOCK = {
  K1:[.86, 6.31, 2, 455, 920, 5.8, 1.12, .96],
  K2:[.86, 7.07, 2, 710, 1380, 5.4, .93, 1.01],
  K3:[.86, 6.53, 2, 548, 960, 4.9, 1.02, 1.02],
  K4:[.86, 6.31, 2, 596, 996, 5.1, 1.05, .99],
  K5:[.86, 7.07, 2, 480, 760, 4.8, 1.11, 1.08],
  K6:[.86, 7.07, 2, 702, 1260, 4.8, .96, 1.03],
  K7:[.86, 7.07, 2, 674, 1320, 5.4, .98, 1.04],
  K8:[.86, 7.07, 2, 526, 860, 5.5, 1.08, 1.07],
  K9:[.86, 6.53, 2, 745, 1350, 5.9, .91, 1.12],
  Kk:[.66, 0, 0, 615, 1210, 5.1, .95, 1.04],
  Kp:[.65, 0, 0, 505, 1000, 3.8, .08, 1.07],
  G: [.82, 7.79, 3, 515, 1070, 4.2, 1.04, 1.00],
  M: [.82, 7.79, 3, 661, 1320, 5.2, .92, 1.06],
  H: [.86, 7.07, 3, 740, 1250, 4.6, .93, 1.00],
  T: [.86, 7.79, 2, 584,  865, 5.8, 1.10, .98],
  C: [.86, 7.79, 3, 580, 1150, 4.1, 1.03, 1.01],
  Y: [.86, 7.07, 3, 800, 1490, 5.6, .86, 1.046],
  F: [.86, 7.07, 3, 800, 1490, 5.6, .86, 1.046],
  Z: [.86, 7.07, 3, 890, 1620, 5.2, .85, 1.026],
  N: [.86, 7.79, 2, 495,  983, 4.9, 1.06, 1.00],
  A: [.86, 6.53, 2, 543,  897, 4.3, 1.02, 1.16],
  I: [.86, 6.53, 2, 685, 1050, 5.4, .96, 1.14],
  S: [.86, 7.07, 2, 490,  760, 5.0, 1.14, 1.15],
  E: [.61, 0, 0,  625, 1210, 3.8, 1.09, 1.22],
}

// Approximate audible ridges in the recordings. The speed axis is inferred,
// not a measured inverter map. Each row gives m/s, two simultaneous pitches
// in Hz, the upper voice's share, and optionally its pitch in regeneration.
// Closely spaced points mark a change of pulse pattern. Both ridges are
// audible during the exchange, without a rapid downward glissando.
const seoulBands = {
  '312025': [[0,210,1300,.84,1400],[6,560,1300,.74,1400],[10,950,1300,.63,1400],
    [15,1380,1690,.33,1610],[22,880,1860,.16]],
  '312014': [[0,170,1332,.81],[6,540,1332,.72],[8,742,1520,.64],
    [10,942,1762,.56],[12,1130,1998,.44],[20,810,2180,.2]],
  '311047': [[0,665,735,.55],[2.5,630,770,.56],[2.7,212,535,.58],
    [3.5,266,685,.39],[4.3,328,832,.47],[5.2,390,962,.55],[5.4,228,580,.33],[9.6,375,750,.49],
    [11,424,850,.42],[11.2,430,595,.6],[19,710,1030,.3]],
  '5111': [[0,655,732,.61],[2,620,780,.57],[2.2,210,552,.8],[4.6,332,830,.66],
    [4.8,200,600,.53],[6.6,263,795,.61],[6.8,295,590,.55],[9.4,384,768,.48],
    [11.6,522,850,.43],[17,745,995,.44],[25,1055,1185,.36]],
  K2:[[0,155,1112,.78],[3.5,560,1112,.65],[5.2,792,1112,.59],[7,1064,1112,.36],
    [7.3,325,1112,.55],[16,742,1680,.26]],
  // Sinjeong D245 and Seongsu 258 both report K2 to the mixer. The
  // former has a narrow 1.6 kHz group on both acceleration and braking.
  '2045':[[0,150,1600,.64],[3,318,1600,.46],[4,419,1600,.38],[5,526,1600,.34],
    [6,625,1600,.32],[6.8,720,1600,.24],[7,288,1600,.22],[8,310,1600,.16],
    [10,379,1310,.13],[12,478,1380,.13],[16,548,1420,.1],[20,664,1330,.09]],
  '2058':[[0,130,1111,.71],[2,401,1111,.62],[3.6,592,1111,.39],[4.5,701,1111,.36],
    [5.4,801,1111,.32],[5.6,269,1111,.38],[7,306,1175,.25],[8,338,1113,.23],
    [10,400,1219,.21],[16,667,1610,.17]],
  K3:[[0,130,1112,.72],[3,476,1112,.62],[5.5,808,1112,.56],[9.7,1340,1630,.31],
    [15,1610,1900,.19]],
  K4:[[0,360,1216,.78],[4,444,1216,.6],[5.6,528,1056,.45],[10.6,700,1400,.29],[17,940,1880,.19]],
  K5:[[0,70,184,.33],[4,248,632,.41],[5.6,316,792,.38],[9.8,476,1190,.27],[19,812,2030,.15]],
  K6:[[0,350,320,.64],[2,330,522,.79],[4,310,800,.73],[7,576,800,.69],[9,750,1078,.47],[17,1320,1700,.2]],
  // Second-batch 762 and 817. In each the rising 1.2–1.4 kHz group
  // gives way to a quieter rising tone around 0.8 kHz.
  K7:[[0,350,1125,.64],[2,409,1203,.68],[4,447,1266,.7],[5,501,1304,.56],
    [5.8,629,1358,.36],[6,643,780,.33],[6.8,649,806,.36],[7,360,824,.44],
    [8,385,866,.45],[10,389,1050,.36],[15,648,1240,.23]],
  K8:[[0,455,1123,.61],[1,510,1168,.61],[2,566,1263,.59],[3,572,1268,.62],
    [4,574,1298,.63],[5,575,1310,.38],[5.2,574,749,.31],[6,573,774,.32],
    [7,568,828,.4],[7.2,363,839,.43],[8,366,860,.44],[11,399,1112,.37],[15,658,1290,.23]],
  K9:[[0,124,1110,.77],[3.4,522,1110,.63],[5,745,1110,.54],[8.3,1188,1330,.34],[13.3,1722,1850,.18]],
  Ka:[[0,150,1130,.63],[2,335,1185,.56],[4,562,1277,.54],[6,777,1375,.51],
    [8,980,1550,.44],[10,1185,1890,.33]],
  Kb:[[0,150,295,.68],[2.4,305,632,.71],[5,540,1108,.65],[7.5,710,1505,.58],[14,1280,1740,.32]],
  Kc:[[0,672,1260,.42,725],[2,738,1312,.42,795],[4,782,1340,.41,938],
    [6,828,1375,.4,995],[6.3,833,1380,.4,752],[8,862,1400,.37,808],
    [10,950,1460,.33,865],[10.3,962,1470,.32,615],[16,1180,1680,.3,912]],
  Kd:[[0,180,732,.7],[3,252,640,.66],[4.6,188,555,.62],[6.2,245,738,.61],
    [7.9,300,600,.54],[9.5,355,710,.48,808],[9.8,362,725,.48,612],[18,600,1060,.4,1010]],
  Ke:[[0,106,1332,.76],[3.4,370,1332,.63],[6.6,720,1332,.52],[9.2,950,1620,.44],[17,1900,2130,.2]],
  KeX:[[0,120,1332,.44],[2.8,450,1332,.32],[4.4,624,1332,.3],[8.6,1126,1582,.27],[13,1520,1726,.2]],
  Kf:[[0,688,1252,.44,732],[3.4,838,1345,.42,1000],[3.7,850,1350,.42,655],
    [6.7,385,940,.45,790],[7,396,946,.45,465],[10,485,1020,.42,582],
    [13.3,580,1180,.39,638],[16.6,655,1310,.36,780]],
  Kg:[[0,140,1332,.58],[4,516,1332,.46],[5.7,696,1332,.42],[7.3,894,1332,.37],
    [9,1110,1486,.3],[10.7,1306,1762,.28],[14,1646,1970,.23],[19,1810,2110,.18]],
  Kh:[[0,565,730,.64],[2,558,785,.68,732],[4.5,545,850,.68,855],[6.2,538,860,.68,950],
    [6.5,542,870,.65,768],[10,670,1040,.61,990],[18,850,1400,.46]],
  Ki:[[0,560,758,.69],[2,555,810,.66,845],[4,542,852,.62,1005],[4.3,537,860,.6,828],
    [7.6,460,920,.52,1000],[14,602,1205,.47],[20,670,1342,.39]],
  Kj:[[0,100,300,.59],[3,173,520,.62],[5,242,725,.59],[7,307,922,.58],
    [10,388,1165,.51],[13,441,1322,.47],[18,452,1375,.37]],
  Kk:[[0,200,1255,.83],[7.5,560,1255,.78],[9.5,690,1310,.72],[11.5,810,1422,.7],
    [13.5,960,1497,.69],[15.5,1110,1772,.67],[17.5,1230,1895,.59]],
  Kl:[[0,190,1110,.77],[3,445,1110,.53],[5,577,1110,.42],[7,725,1180,.35],
    [9,862,1340,.3],[13,1030,1620,.21]],
  Km:[[0,150,1110,.76],[4,520,1110,.72],[6,770,1292,.6],[7,882,1350,.57],[13,1210,1640,.25]],
  Kn:[[0,165,1400,.8],[5,390,1400,.78],[6.2,430,1190,.58],[7.2,570,1290,.46],[9.6,747,1430,.35]],
  Ko:[[0,148,1100,.68],[5,564,1210,.51],[7.5,720,1284,.46],[10,882,1310,.42],
    [15,674,1362,.44],[17.5,760,1544,.39],[20,840,1666,.37],[26,520,1810,.29],
    [36,656,2020,.25],[44,718,2080,.21],[50,784,2256,.17]],
  Kp:[[0,410,1140,.65],[4,566,1106,.65],[8,644,1084,.61],[11,704,1064,.57]],
}

// Air compressors: shaft or rotor frequency in Hz at full speed and the
// relative levels of its first partials, then the share of broadband noise,
// its beat with the shaft and the level. A piston machine thumps with every
// stroke, a screw one hums at the mesh of its lobes, a scroll one is quiet.
// Which fleet has which is an assumption by age; see docs/seoul-audio.md.
const PUMPS = {
  piston:{hz:24.3, partials:[.3,.52,.86,.21,.17,.4,.1,.13,.22], noise:.34, beat:.85, level:.15},
  screw: {hz:49.2, partials:[.31,.12,.08,.1,.72,.05,.04,.06,.09,.38], noise:.27, beat:.2, level:.135},
  scroll:{hz:48.7, partials:[.55,.34,.09,.12], noise:.16, beat:.12, level:.09},
}
const pumpOf = (code,number) => /^K[bj-np]/.test(code) ? 'scroll'
  : /^K[45678a]/.test(code) || ['311047','5111'].includes(number) ? 'piston' : 'screw'

const TAU = 2 * Math.PI
const wave = new Float32Array(16384)
for (let i = 0; i < wave.length; i++) wave[i] = Math.sin(TAU * i / wave.length)
const sin = phase => wave[(phase * 16384) & 16383]
const unit = x => x <= 0 ? 0 : x >= 1 ? 1 : x
const ramp = (a, b, x) => { const t = unit((x-a)/(b-a)); return t*t*(3-2*t) }
const smooth = (a, b, t) => a + (b-a)*t
const saturate = x => Math.abs(x) < .7 ? x : Math.sign(x) * (.7 + .23 * (1 - Math.exp((.7 - Math.abs(x)) / .23)))

// Audible magnetic force components rather than a square-wave inverter
// output. Each ridge has two phase accumulators so a pulse-pattern change
// can release the old tone while the new one starts, in either direction.
class Ridge {
  constructor(rows, column, rate, spread) {
    this.hz = rows.map(row => row[column] ?? row[2])
    this.slots = [0]
    for (let i=1; i<rows.length; i++) {
      const jump = rows[i][0]-rows[i-1][0] < .31 && Math.abs(this.hz[i]-this.hz[i-1]) > 90
      this.slots.push(this.slots[i-1] ^ Number(jump))
    }
    this.voices = [0,.31].map(phase => ({phase, step:0, pitch:0, gain:0, level:0}))
    this.inv = 1/rate
    this.spread = spread
    this.slew = 1 - Math.exp(-this.inv/.008)
    this.fade = 1 - Math.exp(-this.inv/.018)
    this.quadrature = this.odd = 0
  }
  set(i, t, gain, extension) {
    const first = this.voices[this.slots[i-1]], second = this.voices[this.slots[i]]
    if (first === second) {
      first.pitch = (smooth(this.hz[i-1],this.hz[i],t) + extension)*this.inv
      first.level = gain
      this.voices[1-this.slots[i]].level = 0
    } else {
      first.pitch = this.hz[i-1]*this.inv
      second.pitch = this.hz[i]*this.inv
      first.level = gain*Math.sqrt(1-t)
      second.level = gain*Math.sqrt(t)
    }
  }
  sample(flutter, pwm) {
    let tone = 0, quad = 0, odd = 0
    for (let j=0;j<2;j++) {
      const v = this.voices[j]
      if (v.gain < .00001) {
        if (!v.level) continue
        v.step = v.pitch
      }
      v.gain += this.fade*(v.level-v.gain)
      v.step += this.slew*(v.pitch-v.step)
      v.phase += v.step*(1+this.spread*flutter)
      // The measured centre represents 2fc. Wrap after two periods to
      // keep the odd components at fc and 3fc phase-continuous.
      if (v.phase >= 2) v.phase -= 2
      tone += v.gain*sin(v.phase)
      if (pwm) {
        quad += v.gain*sin(v.phase+.25)
        odd += v.gain*(pwm.first*sin(.5*v.phase)+pwm.third*sin(1.5*v.phase))
      }
    }
    this.quadrature = quad
    this.odd = odd
    return tone
  }
}

// A centred bipolar pulse with duty d has coefficient 4 sin(nπd)/(πn).
// Project the three phases at the peak of the third electrical order:
// their relative currents are +½, +½, -1. Keep just the audible odd
// carrier groups. The measured centre and its sidebands supply order 2.
function pulseGroup(n, depth) {
  const w = Math.PI*n
  return 8/(3*w)*(Math.sin(w*(.5+.25*depth))-Math.sin(w*(.5-.5*depth)))
}

// Unit-peak bandpass for a damped mechanical mode. Keeping the centre
// fixed lets rising electrical and tooth orders excite it only in passing.
class BodyMode {
  constructor(rate, hz, q) {
    const w = TAU*hz/rate, alpha = Math.sin(w)/(2*q)
    this.a = 2*Math.cos(w)/(1+alpha)
    this.b = (alpha-1)/(1+alpha)
    this.c = alpha/(1+alpha)
    this.x = this.xx = this.y = this.yy = 0
  }
  sample(x) {
    const y = this.c*(x-this.xx)+this.a*this.y+this.b*this.yy
    this.xx = this.x
    this.x = x
    this.yy = this.y
    return this.y = y
  }
}

class SeoulDrive {
  constructor(mixer,key) {
    const {rate} = mixer
    const bands = this.rows = seoulBands[key]
    this.stepped = key==='311047' || key==='5111'
    this.synchronous = key==='K5'
    this.end = key==='Ko' ? 56 : Math.max(20,bands.at(-1)[0]+4)
    // Relative levels of the narrow upper ridge against the broadband
    // background in the reference clips. The 312025 braking tone is
    // more prominent than its power tone.
    this.field = key==='5111' ? .043 : mixer.code==='K2' ? .039 : .027
    this.upperLevel = key==='312025' ? .61 : key==='312014' ? .58 : key==='311047' ? .79 : 1
    const spread = key==='K2' || key==='Kk' ? .78 : key==='K9' ? .32
      : key==='2058' ? .074 : key==='2045' ? .045 : .021
    this.lower = new Ridge(bands,1,rate,this.stepped ? .06 : .12)
    this.upper = new Ridge(bands,2,rate,spread)
    // Some recordings contain a distinct regenerative carrier. Don't
    // sweep through the intervening frequencies on a notch change.
    this.braking = bands.some(row=>row[4]) ? new Ridge(bands,4,rate,spread) : null
    this.frame = new BodyMode(rate,this.stepped ? 242 : 173,3.2)
    this.cover = new BodyMode(rate,this.synchronous ? 436 : 684,4.6)
    this.fade = 1-Math.exp(-1/(rate*.026))
    this.color = 1-Math.exp(-48/rate)
    this.load = this.gain = this.far = this.first = this.third = 0
  }
  prepare(mixer, power, braking, converter) {
    const {speed} = mixer
    const rows = this.rows
    let i = 1
    while (i < rows.length-1 && speed > rows[i][0]) i++
    const a = rows[i-1], b = rows[i]
    const t = unit((speed-a[0])/(b[0]-a[0]))
    const share = smooth(a[3],b[3],t)
    // Fade the measured low-speed pattern into rotation-locked orders.
    // Never hold the last measured pitch indefinitely at line speed.
    const tail = 1-ramp(.5*this.end,this.end,speed)
    const extension = Math.max(0,speed-b[0])
    const drive = unit(power)*ramp(.01,.53,speed)
    const brake = unit(braking)*ramp(.7,2.2,speed)
    const total = unit(drive+.88*brake)
    this.lower.set(i,t,(1-share)*total*tail,extension*34)
    this.upper.set(i,t,share*(this.braking ? drive : total)*tail,extension*53)
    if (this.braking) this.braking.set(i,t,share*.88*brake*tail,extension*53)
    this.target = total
    const depth = .23+.71*ramp(0,14,speed)
    this.first = pulseGroup(1,depth)
    this.third = pulseGroup(3,depth)
    // Kp's near-zero mechanical level does not attenuate the field of
    // the linear motor. It has neither tooth sound nor rolling contact.
    this.level = converter*(mixer.levitated ? .66 : mixer.stock[6])
    this.gear = mixer.linear ? 0 : ramp(.3,4,speed)*(.7+.3*mixer.outside)
    this.locked = ramp(4,17,speed)
  }
  sample(mixer,p,rotorWobble) {
    this.load += this.fade*(this.target-this.load)
    this.gain += this.fade*(this.level-this.gain)
    const {flutter, secondary, wheel} = mixer
    const low = this.lower.sample(flutter)
    const drive = this.upper.sample(flutter,this)
    const brake = this.braking ? this.braking.sample(flutter,this) : 0
    // Sidebands of the measured centre move apart by twice the electrical
    // frequency on each side. Sine and cosine weights let the two sides
    // differ in strength, as on 312025 under power and in regeneration.
    const s = sin(2*p), c = sin(2*p+.25)
    const width = this.synchronous ? .16 : this.stepped ? .32 : .68
    const upper = this.upperLevel*(drive*(1+width*c)+.26*this.upper.quadrature*s)
      + brake*(1+1.08*c)
    const pulses = (this.upper.odd + (this.braking ? this.braking.odd : 0))*sin(3*p)
    const field = this.field*(upper+low*(1+.21*c)+.65*pulses)
    const magnetic = this.load*(.011*s+.005*sin(4*p+.11)
      + (.004+.009*this.locked)*sin(6*p)+.004*this.locked*sin(12*p))
    const tooth = mixer.mesh+rotorWobble+flutter*1.3
    const mesh = this.gear*(.003+.007*this.load)*(sin(tooth)+.23*sin(2*tooth))
      * (1+.13*sin(2*wheel)+.47*mixer.contact)
    const excitation = field+magnetic+mesh
    const body = this.frame.sample(excitation+.07*this.load*mixer.contact)
    const cover = this.cover.sample(excitation+.08*this.load*mixer.contact)
    this.far = this.gain*(.007*this.load*(sin(2*secondary)+.55*sin(6*secondary))
      + .35*body-.23*cover)
    return this.gain*(excitation+.52*body+.26*cover)
  }
}

// Closing warnings, calibrated from the frequency bands in docs/seoul-audio.md.
// Play the warning behind the last syllables of the spoken cue and during
// travel. Opening is mechanical only. Time is relative to the door event.
function doorWarning(profile,t,rate) {
  if (t<0 || t>=2.57) return 0
  const gate = ramp(0,.025,t)*ramp(0,.1,2.57-t)
  if (profile==='korail') {
    const phase = 541*t/rate + .077*sin(3.8*t/rate) + .014*sin(13*t/rate)
    return gate*(.116+.009*sin(6.3*t))*(sin(phase)+.41*sin(3*phase)+.11*sin(5*phase))
  }
  if (profile==='metro') {
    const high = (t%.91)<.495
    const age = t%.91 - (high ? 0 : .495)
    const phase = (high ? 823 : 671)*age/rate
    const edge = ramp(0,.016,age)*ramp(0,.021,(high ? .495 : .415)-age)
    return gate*edge*(.119+.031*Math.exp(-9*age))*(sin(phase)+.16*sin(2*phase)+.084*sin(3*phase))
  }
  const age = t%1.09
  const bell = (x,f) => x<0 ? 0 : ramp(0,.007,x)*Math.exp(-4.1*x)*(sin(x*f/rate)+.24*sin(x*f*2.008/rate))
  if (profile==='urban') return gate*(.165*bell(age,836)+.19*bell(age-.294,698))
  return gate*(.16*bell(t,532)+.17*bell(t-.69,532)+.15*bell(t-1.31,799)+.14*bell(t-1.53,1066))
}

// Render once when the field bank arrives. The panel and strike timelines
// follow Simulation.step, including the final mechanical lock at 3.60 s.
function koreanDoors(samples, regions, hz, code) {
  const profile = /^K[1cdfhi]/.test(code) ? 'korail' : /^K[234]/.test(code) ? 'metro'
    : /^K[5678]/.test(code) ? 'urban' : 'other'
  // Envelope and motion follow simulated seconds. Render oscillators in
  // real seconds so the warning keeps its pitch even at 4x.
  const rates = [1,2,4]
  const frames = rates.reduce((n,r)=>n+Math.ceil(3.82*hz/r)+Math.ceil(2.36*hz/r),0)
  const pcm = new Int16Array(samples.length+2*frames)
  pcm.set(samples)
  let seed = 1911
  let start = samples.length/2
  for (const rate of rates) for (const opening of [false,true]) {
    const length = Math.ceil((opening ? 2.36 : 3.82)*hz/rate)
    regions[doorKey(opening ? 'krOpen' : 'krClose',rate)] = [start,length]
    const from = opening ? .15 : 1.48, to = opening ? 1.97 : 3.38
    const echo = Math.round(hz*.019)
    let phase=0, roller=0, low=0, high=0
    for (let i=0;i<length;i++) {
      seed = (Math.imul(1664525,seed) + 1013904223) | 0
      const noise = seed/2147483648
      low += .065*(noise-low)
      high += .4*(noise-high)
      const t=i*rate/hz, slide=t-from, hit=t-to
      const speed = ramp(0,.32,slide)*ramp(0,.38,-hit)
      phase += ((opening ? 292 : 247)+187*speed+5*sin(5*t))/hz
      roller += (13+19*speed)/hz
      let val = speed*((.58+.15*sin(roller))*low+.073*(high-low)
        +.047*sin(phase)+.024*sin(phase*2.012)+.009*sin(phase*4.018))
      if (slide>-.09 && slide<.72) val += (noise-high)*.33*Math.exp(-7*(slide+.09))
      // Paired door leaves reach the stops slightly apart. A separate, much
      // brighter snap marks the interlock after the rubber seal compresses.
      const knock = (x,f) => x<0 || x>.29 ? 0 :
        (.43*sin(f*x/rate)+.21*sin(2.91*f*x/rate))*Math.exp(-27*x)+.47*noise*Math.exp(-56*x)
      val += .46*knock(slide+.071,206) + knock(hit,opening?112:89) + .61*knock(hit-.067,127)
      val += .49*knock(hit+(opening?-.13:-.22),338)
      if (!opening) val += doorWarning(profile,t-.92,rate)
      const reflection = i<echo ? 0 : pcm[2*(start+i-echo)]/32768
      pcm[2*(start+i)] = pcm[2*(start+i)+1] = 31000*Math.tanh(val+.14*reflection)
    }
    start += length
  }
  return pcm
}

function doorKey(name,rate) {
  return rate===2 || rate===4 ? name+rate : name
}

// Parse the little-endian PCM16 bank at its source rate.
function pcm16(wav) {
  const view = new DataView(wav)
  for (let i = 12; i + 8 <= view.byteLength;) {
    const tag = view.getUint32(i)
    const size = view.getUint32(i + 4, true)
    if (tag === 0x64617461) return new Int16Array(wav, i + 8, size / 2)
    i += 8 + size + (size & 1)
  }
  throw Error('Unable to read rail sound bank')
}

class Sample {
  constructor() {
    this.start = this.frames = this.begin = this.cursor = this.pitch = 0
    this.left = this.right = this.level = this.pan = 0
    this.loop = false
    this.end = Infinity
    this.door = ''
  }
  enable(region, level, pitch, pan, begin, duration, loop = false) {
    this.door = ''
    this.start = region[0]
    this.frames = region[1]
    this.cursor = 0
    this.level = level
    this.pitch = pitch
    this.pan = pan
    this.begin = begin
    this.end = begin + duration
    this.loop = loop
    this.left = this.right = 0
  }
  mix(samples, left, right, offset, size, at, ratio, level, pitch, pan) {
    if (!this.frames || (!this.cursor && at < this.begin)) return
    const n = this.frames, first = this.start
    const gain = level * ramp(0, .24, this.end - at) / 32768
    if (at >= this.end) { this.frames = 0; return }
    const step = pitch * ratio
    const l = gain * Math.sqrt(1-pan)
    const r = gain * Math.sqrt(1+pan)
    const dl = (l - this.left) / size
    const dr = (r - this.right) / size
    if (this.loop && level < .00001 && !this.left && !this.right) {
      this.cursor = (this.cursor + size * step) % n
      return
    }
    let x = this.cursor, vl = this.left, vr = this.right
    for (let i = offset, end = offset + size; i < end; i++, x += step) {
      if (x >= n) {
        if (!this.loop) { this.frames = 0; break }
        x -= n
      }
      const j = x | 0
      const f = x - j
      const a = (first+j)*2
      const b = j + 1 < n ? a + 2 : first*2
      left[i] += (vl += dl) * (samples[a] + f * (samples[b] - samples[a]))
      right[i] += (vr += dr) * (samples[a+1] + f * (samples[b+1] - samples[a+1]))
    }
    this.cursor = x
    this.left = l
    this.right = r
  }
}

// Independent room paths with cross-coupled, damped late reflections. As a
// portal opens the running noise loses its short tunnel slap and its tail.
class Space {
  constructor(rate) {
    this.rate = rate
    this.a = new Float32Array(Math.round(.0133 * rate))
    this.b = new Float32Array(Math.round(.0191 * rate))
    this.c = new Float32Array(Math.round(.0397 * rate))
    this.d = new Float32Array(Math.round(.0533 * rate))
    this.ia = this.ib = this.ic = this.id = 0
    this.hl = this.hr = this.loL = this.loR = this.dcL = this.dcR = 0
    this.master = 0
  }
  process(left, right, offset, size, tunnel, platform, outside, opening, volume, seoul) {
    const { a,b,c,d } = this
    const tail = .31 + .31 * tunnel + .15 * platform
    const wet = (seoul ? tunnel*.27 + platform*.062 : .04 + tunnel*.23 + platform*.12) * (.72 + outside * .65)
    const damp = 1 - Math.exp(-TAU * 3650 / this.rate)
    const lp = 1 - Math.exp(-TAU * (3750 + 9700*outside + 2450*opening) / this.rate)
    const hp = 1 - Math.exp(-TAU * 26 / this.rate)
    const gainStep = (volume - this.master) / size
    for (let i = offset, end = offset+size; i < end; i++) {
      const l = left[i], r = right[i]
      const al = a[this.ia], br = b[this.ib], cl = c[this.ic], dr = d[this.id]
      this.hl += damp * (cl - this.hl)
      this.hr += damp * (dr - this.hr)
      a[this.ia] = l + .27*br
      b[this.ib] = r - .24*al
      c[this.ic] = .61*al + .3*r + tail * .7071 * (this.hl + this.hr)
      d[this.id] = .61*br + .3*l + tail * .7071 * (this.hl - this.hr)
      if (++this.ia === a.length) this.ia = 0
      if (++this.ib === b.length) this.ib = 0
      if (++this.ic === c.length) this.ic = 0
      if (++this.id === d.length) this.id = 0
      this.loL += lp * (l + wet*(.62*al + .3*br + .78*cl + .4*dr) - this.loL)
      this.loR += lp * (r + wet*(.58*br + .3*al + .82*dr - .29*cl) - this.loR)
      this.dcL += hp * (this.loL - this.dcL)
      this.dcR += hp * (this.loR - this.dcR)
      this.master += gainStep
      left[i] = saturate((this.loL - this.dcL) * this.master)
      right[i] = saturate((this.loR - this.dcR) * this.master)
    }
  }
}

// Resonances of a struck car body and of glass, in Hz, with their decay.
const BODY = [[63,5.2],[287,7.5],[463,9],[811,12],[1279,16],[1973,21]]
// Who calls out, and when: region, start, pitch, level and pan.
const CRIES = [['shout',.42,1.03,.8,.2],['scream',.78,1,.95,-.28],['cry',1.62,.94,.8,.36],['scream',2.9,.87,.72,.31],
  ['shout',3.7,.9,.62,-.36],['cry',4.9,1.07,.55,-.16],['scream',6.1,1.12,.42,.05]]

// The derailment replaces the running mix: every blow to the train, the
// wheels in the ballast, the passengers, and the sirens afterwards. All of it
// follows the clock of the derailment, so a pause holds it and nothing can
// outlive the ride.
class DerailmentSound {
  constructor({cause,speed,side,car,duration,impacts},hz) {
    this.duration = duration
    this.car = car
    this.side = side
    this.strength = .51+.49*unit(speed/110)
    // Without a scene, the usual blows for the cause.
    this.blows = impacts?.length ? impacts : (cause==='collision' ? [0,.087,.26,.54,1.03,1.68]
      : cause==='buffer' ? [0,.19,.47,.92] : [0,.13,.32,.59,.96,1.45,2.13]).map((at,i)=>(
      {at,force:1/(1+.25*i),car,kind:'crash'}))
    this.hz = hz
    this.low = 1-Math.exp(-TAU*190/hz)
    this.high = 1-Math.exp(-TAU*2300/hz)
    this.edge = 1-Math.exp(-TAU*5200/hz)
    this.age = this.next = this.body = this.ring = this.air = this.level = 0
    this.modes = new Float64Array(BODY.length)
    this.phases = new Float64Array(BODY.length)
    this.scrape = this.hit = this.glass = this.shard = this.chirp = 0
    this.crowd = new Sample()
    this.murmur = new Sample()
    this.voices = CRIES.map(()=>new Sample())
    this.called = 0
    this.wail = this.horn = this.muffleL = this.muffleR = 0
    this.paused = false
  }

  update(frame) {
    const {elapsed=0,after=0} = frame.derailment ?? {}
    this.age = Math.max(this.age,elapsed+after)
    this.paused = !!frame.paused || !frame.volume
  }

  render(engine,left,right,offset,size) {
    if (this.paused && this.level < .00001) return
    const frame = engine.goal
    const quiet = !!frame.derailment?.quiet
    const inside = frame.camera === 'cab' || frame.camera === 'passenger' || frame.camera === 'window' || frame.camera === 'front'
    const inv = 1/this.hz
    const gain = this.paused ? 0 : .56*this.strength*unit(frame.volume)
    const fade = 1-Math.exp(-inv*170)
    const release = Math.exp(-inv*11), shatter = Math.exp(-inv*3.4), tick = Math.exp(-inv*620)
    this.voicesTo(engine,left,right,offset,size,quiet,inside)
    // The walls of a car hold the voices back when heard from outside.
    const muffle = inside ? 1 : 1-Math.exp(-TAU*1500*inv)
    for(let i=offset,end=offset+size;i<end;i++){
      const t = this.age
      // A late frame skips old blows instead of stacking them into one.
      while(this.next<this.blows.length && t>=this.blows[this.next].at){
        const blow = this.blows[this.next++], late = t-blow.at
        if(late<.5){
          const distance = Math.abs((frame.carIndex??0)-blow.car)
          const force = blow.force*Math.exp(-11*late)/(1+.16*distance)*(quiet?.42:1)*(blow.kind==='derail'?.6:1)
          this.hit = Math.min(1,this.hit*.5+force)
          for(let k=0;k<BODY.length;k++)this.modes[k] = Math.min(1,this.modes[k]*.5+force*(.55+.45*Math.abs(engine.random())))
          if(blow.kind==='break'||blow.kind==='crash'&&blow.force>.3)this.glass = Math.min(1,this.glass+force*.8)
        }
      }
      const rest = Math.max(0,1-t/this.duration)
      const noise = engine.random(), crack = engine.random()
      this.body += this.low*(noise-this.body)
      this.ring += this.high*(noise-this.ring)
      this.air += this.edge*(noise-this.air)
      let metal = 0
      for(let k=0;k<BODY.length;k++){
        this.phases[k] += BODY[k][0]*(1+.05*this.hit)*inv
        metal += this.modes[k]*sin(this.phases[k])
      }
      this.scrape += (640+930*rest+61*this.ring)*inv
      // Splinters: short high pings, thinning out as the glass settles.
      if(crack>1-.012*this.glass){this.shard=this.glass*(.5+.5*Math.abs(noise));this.chirp=.6+.4*crack}
      const splinter = this.shard*(noise-this.air)*this.chirp
      this.level += fade*(gain-this.level)
      const knock = .24*metal+this.hit*(.62*this.ring+1.9*this.body)
      const drag = ramp(0,.085,t)*rest*rest*(quiet?.5:1)
      const grind = drag*(.23*(this.ring-this.body)+1.5*this.body+.034*sin(this.scrape)*(1+.6*this.ring))
      let siren = 0
      if(t>this.duration){
        // A fire engine rises and falls, an ambulance alternates two tones.
        const u = t-this.duration, near = ramp(.2,4,u)*(.35+.65*(1-ramp(14,24,u)))*(1-ramp(60,75,u))
        const swing = (u/4.4)%1, rise = swing<.55 ? ramp(0,.55,swing) : 1-ramp(.55,1,swing)
        this.wail += (480+760*rise)*inv
        this.horn += ((u*1.35)%1<.5?960:770)*inv
        siren = near*(.030*(sin(this.wail)+.42*sin(3*this.wail)+.16*sin(5*this.wail))+.017*(sin(this.horn)+.35*sin(3*this.horn))*ramp(2.5,7,u))*(quiet?.6:1)
      }
      const pan = .26*this.side*rest
      const sample = knock+grind+.55*splinter
      this.muffleL += muffle*(left[i]-this.muffleL)
      this.muffleR += muffle*(right[i]-this.muffleR)
      left[i] = saturate(this.level*(this.muffleL+sample*(1-pan)+siren*1.12))
      right[i] = saturate(this.level*(this.muffleR+sample*(1+pan)+siren*.88))
      if(!this.paused)this.age += inv
      this.hit *= release
      this.glass *= shatter
      this.shard *= tick
      for(let k=0;k<BODY.length;k++)this.modes[k] *= 1-BODY[k][1]*inv
    }
  }

  // The people on board, louder inside the train.
  voicesTo(engine,left,right,offset,size,quiet,inside) {
    const {samples,regions,ratio} = engine
    if (!samples || !regions?.panic || this.paused) return
    const t = this.age, volume = quiet ? 0 : inside ? 1 : .6
    if (!this.crowd.frames && t<this.duration) {
      this.crowd.enable(regions.panic,1,1,0,0,Infinity,true)
      this.murmur.enable(regions.crowd,1,.92,0,0,Infinity,true)
    }
    const after = t-this.duration
    const panic = volume*.72*ramp(.25,1.3,t)*(1-.55*ramp(this.duration*.7,this.duration+2,t))*(1-ramp(3,16,after))
    const rest = volume*.42*ramp(1.6,4,t)*(1-ramp(6,26,after))
    this.crowd.mix(samples,left,right,offset,size,t,ratio,panic,.97,.1*this.side)
    this.murmur.mix(samples,left,right,offset,size,t,ratio,rest,.92,-.18*this.side)
    while(this.called<CRIES.length && t>=CRIES[this.called][1]){
      const [key,at,pitch,level,pan] = CRIES[this.called]
      // Fewer call out when the train only just leaves the rails.
      if(t-at<.4 && at<this.duration+.5 && (this.called<2||this.strength>.68))
        this.voices[this.called].enable(regions[key],level,pitch,pan,at,Infinity)
      this.called++
    }
    for(const v of this.voices)if(v.frames)v.mix(samples,left,right,offset,size,t,ratio,v.level*volume*.85,v.pitch,v.pan)
  }
}

export class RailMixer {
  constructor(sampleRate, options) {
    this.rate = sampleRate
    this.code = options.code === 'Mb' ? 'M' : options.code
    this.stock = STOCK[this.code] ?? (/^K[bj-n]/.test(this.code)?STOCK.K9:this.code?.startsWith('K')?STOCK.K1:STOCK.G)
    this.linear = this.code === 'E' || this.code === 'Kk' || this.code === 'Kp'
    this.tyres = this.code === 'Kj' || this.code === 'Kn'
    this.levitated = this.code === 'Kp'
    const number = String(options.number)
    let key = this.code
    if (key==='K1') key = ['312014','311047','5111'].includes(number) ? number : '312025'
    if (key==='K2' && (number==='2045' || number==='2058')) key = number
    this.drive = seoulBands[key] ? new SeoulDrive(this,key) : null
    this.regen = this.air = this.pressure = 0
    this.motorLevel = 1
    this.space = new Space(sampleRate)
    this.started = this.disposed = false
    this.derailment = null
    this.seed = 3569 + this.code.charCodeAt(0) * 17881
    this.time = this.liveTime = this.position = this.error = this.sinceFrame = 0
    this.buzzerAt = -Infinity
    this.buzzerPhase = 0
    this.speed = this.power = this.brake = this.opening = this.station = this.tunnel = 0
    this.steer = this.outside = this.front = this.cab = this.window = this.level = 0
    this.approach = 1
    this.relative = Infinity
    this.crossSpeed = this.crossLevel = 0
    this.doppler = 1
    this.impact = this.ringing = this.metal = 0
    this.bass = this.floor = this.contact = this.flutter = 0
    this.wheel = this.phase = this.secondary = this.inverter = this.hf = this.mesh = 0
    this.fan = this.auxiliary = this.whistle = this.lastNote = 0
    this.voices = Array.from({ length:32 }, () => new Sample())
    this.loop = {}
    // Curve of a turnout under the car, and how much it rocks the body.
    this.turning = this.sway = 0
    this.pump = PUMPS[pumpOf(this.code,number)]
    this.pumpSpin = this.pumpGain = this.pumpPhase = this.pumpHiss = this.pumpAir = 0
    this.purge = this.purgeAge = 0
    this.lastValve = this.lastClick = -10
    this.length = options.length || 20
    const b = this.length * .34, w = this.linear ? .94 : 1.055
    // Two wheelsets at each bogie, plus the closest bogie of the following car.
    this.axles = [b+w, b-w, -b+w, -b-w, -this.length+b+w, -this.length+b-w]
    // The knocks of a turnout also carry from the bogie of the car in front.
    this.ahead = [this.length-b+w, this.length-b-w]
    if (options.pcm) this.bank(options)
  }

  random() {
    let n = this.seed | 0
    n ^= n << 13
    n ^= n >>> 17
    n ^= n << 5
    this.seed = n
    return n / 2147483648
  }
  bank({ index, pcm }) {
    this.samples = pcm16(pcm)
    this.ratio = index.rate / this.rate
    this.regions = {...index.regions}
    if (this.code.startsWith('K')) this.samples = koreanDoors(this.samples,this.regions,index.rate,this.code)
    for (const key of ['vent','platform','roll','rail','roar','draft','pass','flange','friction']) {
      const voice = this.loop[key] = new Sample()
      voice.enable(this.regions[key], 0, 1, 0, 0, Infinity, true)
      voice.cursor = (.5 + .48*this.random()) * voice.frames
    }
  }
  play(key, level, pitch = 1, pan = 0, at = this.time, duration = Infinity) {
    if (!this.samples) return
    let quiet = this.voices[0]
    for (const voice of this.voices) {
      if (!voice.frames) { quiet = voice; break }
      if (voice.level < quiet.level) quiet = voice
    }
    const door = key === 'krOpen' || key === 'krClose'
    quiet.enable(this.regions[door ? doorKey(key,this.goal?.rate) : key], level, pitch, pan, at, duration)
    if (door) quiet.door = key
  }
  /** The train is back on the rails, some seconds earlier. */
  rewind(at) {
    this.derailment = null
    for (const v of this.voices) v.frames = 0
    this.goal = undefined
    this.started = false
    this.time = this.liveTime = at
    this.buzzerAt = -Infinity
    this.lastValve = this.lastClick = -10
    this.level = 0
  }
  receive(msg) {
    if (this.disposed) return
    if (msg.type === 'dispose') {
      this.disposed = true
      this.derailment = null
      this.samples = null
      return
    }
    if (msg.type === 'bank') { this.bank(msg); return }
    if (msg.type === 'rewind') { this.rewind(msg.at); return }
    if (msg.type === 'event') { this.event(msg); return }
    if (msg.type !== 'frame') return
    const previous = this.goal
    this.goal = msg
    if (msg.derailment || this.derailment) {
      if (!this.derailment) {
        this.derailment = new DerailmentSound(msg.derailment,this.rate)
        for (const v of this.voices) v.frames = 0
      }
      this.derailment.update(msg)
      this.started = true
      this.sinceFrame = 0
      return
    }
    if (previous?.rate !== msg.rate && this.code.startsWith('K')) {
      for (const v of this.voices) if (v.frames && v.door) {
        const [start,frames] = this.regions[doorKey(v.door,msg.rate)]
        v.cursor *= frames/v.frames
        v.start = start
        v.frames = frames
      }
    }
    this.time = msg.at
    if (msg.doors>0 && msg.at>=this.buzzerAt) this.buzzerAt = -Infinity
    this.sinceFrame = 0
    if (!previous || Math.abs(msg.position - this.position) > 8) {
      this.position = msg.position
      this.speed = msg.speed
      this.station = msg.station
      this.tunnel = msg.tunnel
      this.opening = msg.doors
      this.started = true
    }
    this.error = msg.position - this.position
    if (Number.isFinite(msg.passing)) {
      // Reconstruct signed separation from the two train centres. The other
      // train reaches the front car before the centre-to-centre distance is 0.
      const dt = previous ? msg.at - previous.at : 0
      if (!previous || !Number.isFinite(previous.passing)) {
        this.approach = 1
        this.crossSpeed = 12 + msg.speed
      } else if (dt > .001) {
        const speed = (previous.passing - msg.passing) / dt
        if (Math.abs(speed) > .05) this.approach = Math.sign(speed)
        this.crossSpeed = smooth(this.crossSpeed, Math.min(64, Math.abs(speed)), .35)
      }
      const next = msg.passing * this.approach - msg.earOffset
      if (Number.isFinite(this.relative) && next < this.relative && this.relative - next < 8) {
        const seam = msg.half - next
        const before = msg.half - this.relative
        if (seam >= 0 && seam <= msg.half * 2 && Math.floor(seam/this.length) !== Math.floor(before/this.length)) {
          this.play('seam2', .135 * unit(this.crossSpeed / 20), 1.12+this.random()*.08, .74)
        }
      }
      this.relative = next
    } else {
      this.relative = Infinity
      this.crossSpeed = 0
    }
    // Changing listening position is not a brake application.
    if (msg.air !== undefined && (!previous || msg.carIndex !== previous.carIndex))
      this.pressure = msg.cylinder ?? msg.air*360
    if (msg.paused || !previous) return
    // The compressor stops: the dryer blows its water out.
    if (previous.pump && !msg.pump && this.pumpSpin > .5) {
      this.purge = 1
      this.purgeAge = 0
    }
    if (msg.drive && msg.notch !== previous.notch && msg.camera === 'cab' && msg.at - this.lastClick > .055) {
      this.lastClick = msg.at
      this.play('relay', .21, .86+this.random()*.06, -.48)
    }
    if (msg.air !== undefined) {
      if (msg.cutOut !== previous.cutOut && msg.camera==='cab')
        this.play('relay', .26, msg.cutOut ? .77 : 1.12, -.38)
      // Hiss belongs to cylinder filling and release, not the driver
      // moving the handle when electric braking takes the entire load.
      const pressure = msg.cylinder ?? msg.air*360
      const delta = pressure-this.pressure
      if (msg.speed > .45 && Math.abs(delta) > 31 && msg.at-this.lastValve > .34) {
        const strength = .1 + .27*unit(Math.abs(delta)/210)
        this.play(delta>0?'breathe':'release', strength, delta>0?.94:1.08, .27, msg.at, .58)
        this.lastValve = msg.at
        this.pressure = pressure
      } else if (msg.speed <= .45) this.pressure = pressure
    } else if (msg.brake > .29 && previous.brake <= .29 && msg.speed > 2 && msg.at-this.lastValve > 3) {
      this.lastValve = msg.at
      this.play('breathe', .23, .85 + this.random()*.08, .27)
    }
  }
  event({ name, at, side }) {
    if (this.derailment) return
    if (name==='buzzer') {
      if (this.code.startsWith('K') && this.buzzerAt!==at) {
        this.buzzerAt = at
        this.buzzerPhase = 0
      }
      return
    }
    if (name==='close' || name==='unlock' || name==='depart') this.buzzerAt = -Infinity
    const pan = side * .47, tone = this.stock[7]
    const scatter = this.random() * .027
    const korean = this.code.startsWith('K')
    if (korean && (name === 'lock' || name === 'opened')) return
    if (korean && (name === 'close' || name === 'unlock')) {
      this.play(name === 'close' ? 'krClose' : 'krOpen', .68, 1, pan, at)
      return
    }
    switch (name) {
      case 'close':
        this.play('chime', .6, tone, pan * .5, at)
        if ((this.goal?.rate ?? 1) < 4) this.play('chime', .52, tone, pan * .5, at+1.32)
        this.play('switch', .28, .91+scatter, pan, at+1.425)
        this.play('slide', .26, .91+scatter, pan, at+1.47, 1.88)
        this.play('shut', .63, .97+scatter, pan, at+3.325)
        this.play('shut', .23, .92-scatter, -pan*.5, at+3.419)
        break
      case 'lock':
        this.play('latch', .33, 1.12+scatter, pan, at)
        this.play('relay', .16, 1.01, -.23, at+.13)
        break
      case 'unlock':
        this.play('switch', .31, .96-scatter, pan, at)
        this.play('chime', .45, tone*1.03, pan*.5, at+.05)
        this.play('slide', .31, .99+scatter, pan, at+.198, 1.76)
        this.play('open', .56, .99+scatter, pan, at+1.916)
        this.play('open', .21, 1.06-scatter, -pan*.6, at+2.014)
        break
      case 'opened':
        this.play('relay', .1, .87, pan, at)
        break
      case 'depart':
        if (!korean) this.play('latch', .28, .88, .29, at)
        if (this.random() > -.18) this.play('release', .22, 1.1+scatter, -.28, at+.043, 1.6)
        else this.play('valve', .192, .84+scatter, -.24, at+.06, .94)
        break
      case 'approach':
        this.play('relay', .16, .87, .21, at)
        break
      case 'arrival':
        if (!korean) this.play('open', .22, .72, .1, at)
        this.play('breathe', .29, .84, -.31, at+.045)
        this.play('valve', .184, 1.02+scatter, .24, at+.15, .95)
        break
      case 'brake':
      case 'miss':
        this.play('thump', .4, .81, -.08, at)
        this.play('valve', .52, 1.05, -.19, at+.04)
        break
    }
  }

  // Post-lock departure buzzer. The envelope uses simulation time, while
  // the 420 Hz reed and its harmonics run on the physical audio clock.
  buzzer(left,right,offset,size,rate) {
    const age = this.time-this.buzzerAt
    const gain = .085*(.68+.32*this.cab-.26*this.outside)
    for (let i=0;i<size;i++) {
      const t = age+i*rate/this.rate
      if (t>=.8) { this.buzzerAt=-Infinity; break }
      if (t<0) continue
      const p = this.buzzerPhase
      const wave = sin(p)+.34*sin(3*p)+.16*sin(5*p)
      const sound = gain*ramp(0,.012,t)*ramp(0,.016,.8-t)*wave*(1+.13*sin(p/10))
      left[offset+i] += sound
      right[offset+i] += .94*sound
      this.buzzerPhase = (p+420/this.rate)%10
    }
  }

  joints(from, to, speed, rate) {
    if (this.levitated || this.tyres || speed < .32 || to <= from) return
    for (let i = 0; i < this.axles.length; i++) {
      // Vary seam strength along the right of way. Most welded seams are
      // almost silent.
      const axle = this.axles[i]
      const id = Math.floor((to + axle) / 25)
      if (id === Math.floor((from + axle) / 25)) continue
      const wear = ((Math.imul(id, 16807) + 47) & 255) / 255
      const severity = id % 5 === 0 ? .95 : .1 + .68*wear*wear
      const near = i < 2 ? 1 : i < 4 ? .76 - this.cab*.32 : .31
      const grade = severity * near * Math.sqrt(unit(speed/15) / rate)
      const pan = (i < 2 ? .21 : -.27) + this.random()*.117
      const pitch = .84 + speed*.014 + this.random()*.087
      this.play(i % 3 === 0 ? 'seam1' : i % 3 === 1 ? 'seam2' : 'seam3', .46*grade, pitch, pan)
      this.play('thump', (.19+this.outside*.19)*grade, .61 + pitch*.44, pan, this.time+.005)
      this.impact = Math.max(this.impact, grade)
      this.ringing = Math.max(this.ringing, grade)
    }
  }

  // Every axle meets the tip of the blades, the entry of the guard rail and
  // the gap in front of the nose of the crossing. Over the gap a wheel drops
  // off one rail and climbs the next one: two blows, a gap apart.
  turnouts(from, to, speed, rate) {
    let turning = 0
    const list = this.goal.turnouts
    if (list && !this.levitated && !this.tyres) {
      const car = this.goal.carIndex ?? 0
      const last = car >= Math.round(2*this.goal.half/this.length) - 1
      for (const t of list) {
        const gap = .027*t.number
        const near = Math.min(t.toe,t.frog)-1, far = Math.max(t.toe,t.frog)+12
        const curved = t.turn ? 1.2 : 1
        for (let i = 0; i < 8; i++) {
          // No car behind the last one and none before the first.
          if (i > 5 ? !car : i > 3 && last) continue
          const axle = i > 5 ? this.ahead[i-6] : this.axles[i]
          const a = from + axle, b = to + axle
          if (t.turn && i < 4 && b > near && b < far) turning += .25*t.turn
          if (b <= a || speed < .32) continue
          const distance = i < 2 ? 1 : i < 4 ? .8 - this.cab*.3 : i < 6 ? .34 : .37 + .1*this.cab
          const force = distance * curved * Math.sqrt(unit(speed/15) / rate)
          const pan = i < 2 || i > 5 ? .19 : -.24
          if (a < t.toe && t.toe <= b) this.strike('seam2', .41*force, 1.13, .9, pan)
          if (a < t.frog-2.6 && t.frog-2.6 <= b) this.strike('seam3', .27*force, 1.52, 1.12, -pan)
          if (a < t.frog-gap && t.frog-gap <= b) this.strike('seam1', .99*force, .93, .74, pan)
          if (a < t.frog+gap && t.frog+gap <= b) this.strike('seam3', .81*force, 1.04, .86, pan)
        }
      }
    }
    this.turning = turning
  }
  strike(key, grade, pitch, depth, pan) {
    const scatter = this.random()*.05
    this.play(key, .46*grade, pitch+scatter, pan)
    this.play('thump', (.23+this.outside*.17)*grade, depth+scatter, pan, this.time)
    this.impact = Math.max(this.impact, grade)
    this.ringing = Math.max(this.ringing, grade)
  }

  // Under the nearest car that has one. It runs up and down in simulated
  // time, but keeps its pitch at every speed of the game.
  compressor(left, right, offset, size, dt, rate) {
    const {pump, pumpAt} = this.goal
    this.pumpSpin = smooth(this.pumpSpin, pump ? 1 : 0, 1 - Math.exp(-dt*rate*(pump ? 3.1 : 4.6)))
    if (!pump && this.pumpSpin < .0005) this.pumpSpin = 0
    if (!this.pumpSpin && !this.purge) return
    const {hz, partials, noise, beat, level} = this.pump
    const apart = Math.abs(pumpAt)/8
    const gain = (1 + .25*this.outside - .1*this.cab) / (1 + apart*apart)
    const step = hz*(.22+.78*this.pumpSpin)/this.rate
    const loud = level*this.pumpSpin*gain
    const slew = 1 - Math.exp(-1/(this.rate*.02))
    const low = 1 - Math.exp(-TAU*920/this.rate), wide = 1 - Math.exp(-TAU*2300/this.rate)
    const age = rate/this.rate
    // From the side windows a train lies left and right, else ahead.
    const pan = Math.sign(pumpAt)*unit(apart*.4)*(.1+.5*this.window+.25*this.outside)
    const l = Math.sqrt(1-pan), r = Math.sqrt(1+pan)
    for (let i = offset, end = offset+size; i < end; i++) {
      this.pumpGain += slew*(loud-this.pumpGain)
      this.pumpPhase += step
      if (this.pumpPhase >= 1) this.pumpPhase--
      const n = this.random(), p = this.pumpPhase
      this.pumpHiss += low*(n-this.pumpHiss)
      this.pumpAir += wide*(n-this.pumpAir)
      let tone = 0
      for (let k = 0; k < partials.length; k++) tone += partials[k]*sin((k+1)*p)
      const stroke = .5 + .5*sin(3*p)
      let sample = this.pumpGain*(.42*tone + noise*this.pumpHiss*(1-beat+2*beat*stroke*stroke))
      if (this.purge) {
        const t = this.purgeAge
        sample += .46*gain*ramp(0,.006,t)*(.8*Math.exp(-13*t)+.2*Math.exp(-3.4*t))*(n-this.pumpAir)
        this.purgeAge += age
        if (this.purgeAge > 1.6) this.purge = 0
      }
      left[i] += l*sample
      right[i] += r*sample
    }
  }

  recordings(left, right, offset, size) {
    const { station, tunnel, outside, window, cab, speed, steer, opening, brake } = this
    const movement = ramp(.18, 4, speed)
    const fast = ramp(5, 19, speed)
    const run = unit(speed/20)
    const field = this.loop
    const ratio = this.ratio
    const data = this.samples
    const t = this.time
    const side = this.goal.side
    const lfo = sin(this.liveTime * .29)
    const track = this.position * .001
    const rough = 1 + .075 * sin(track * 9.86) + .034 * sin(track * 24.33)
    const tube = tunnel * (1 - .69 * station)
    const cabin = 1 - outside * .72 - window*.13
    const pace = .82 + .19 * run
    const platform = station * (.12 + .37 * opening + outside * .58 + window*.14) * (1-.32*cab-.27*this.front)
    const contact = this.levitated ? 0 : this.tyres ? .19 : 1
    const slow = movement * (1-.58*fast) * (.24 + .23*run) * (1-.34*outside) * contact
    const rail = movement * (.07 + run*.43) * (.81 + .25*tube) * (1-.44*outside) * contact
    const roar = tube * (.11 + .46*fast) * movement * (this.linear ? 1.17 : 1)
    const draft = movement * (.12 + .88*run) * (.044 + .15*window + .07*tube + .48*outside + .17*this.front + .02*cab)
    // The curve of a turnout is much sharper than the line's own.
    const bend = steer + .0034*this.sway
    const flange = this.levitated || this.tyres ? 0 : unit(Math.abs(bend) * 212) * ramp(3, 10, speed)
    // Let the descending regenerative sound lead. Only bring up sustained pad
    // friction for the low-speed portion of the stop.
    const braking = this.goal.air===undefined
      ? unit(brake*1.5) * ramp(.05, .83, speed) * (1 - ramp(2.3, 8.35, speed))
      : this.air * ramp(.05,.83,speed) * (1.47-.69*ramp(2.3,8.35,speed))
    const pressure = .83 + .17 * sin(.44*this.liveTime)**2
    const friction = (braking * pressure * .22 + flange * .071) * (.86 + .33*outside + .18*window) * contact
    field.vent.mix(data, left, right, offset, size, t, ratio, cabin*(.193 + .021*lfo), .997, -.04)
    field.platform.mix(data, left, right, offset, size, t, ratio, platform, .985, side*.29)
    field.roll.mix(data, left, right, offset, size, t, ratio, slow*rough, .7 + run*.52, .09)
    field.rail.mix(data, left, right, offset, size, t, ratio, rail*rough, .67 + run*.46, -.19)
    field.roar.mix(data, left, right, offset, size, t, ratio, roar*rough, pace*.986, .16)
    field.draft.mix(data, left, right, offset, size, t, ratio, draft*rough, .8 + run*.37, side*.29*window)
    field.flange.mix(data, left, right, offset, size, t, ratio, flange * (this.linear ? .53 : .31),
      .86 + .15*run, -.4 * clampCurve(bend))
    field.friction.mix(data, left, right, offset, size, t, ratio, friction, .79 + .16*run + .017*lfo,
      -.34 * clampCurve(bend))
    // Air displacement, wheels and the two ends of an opposing train follow
    // its relative position. Leave the field voice turning between encounters.
    const near = Number.isFinite(this.relative)
    const longitudinal = near ? this.relative - this.sinceFrame * this.crossSpeed * this.goal.rate : 0
    const gap = near ? Math.abs(longitudinal) - this.goal.half : Infinity
    const incidence = longitudinal / Math.hypot(longitudinal, 12)
    const push = (.21 * (1 - ramp(3, 78, gap)) + .71 * (1 - ramp(-4, 9, gap))
      + .27 * (1 - ramp(0, 9, Math.abs(gap)))) * ramp(.9, 9, this.crossSpeed)
    const pass = push * (.59 + .59*outside + .26*window + .12*cab) * (1+.12*sin(longitudinal/this.length))
    this.crossLevel = smooth(this.crossLevel, pass, .08)
    this.doppler = smooth(this.doppler, 343 / (343 - this.crossSpeed * incidence), .035)
    const crossPan = smooth(.66, -side*incidence*.43, window)
    field.pass.mix(data, left, right, offset, size, t, ratio, this.crossLevel, this.doppler, crossPan)
    for (let i = 0; i < this.voices.length; i++) {
      const v = this.voices[i]
      if (v.frames) {
        const wall = v.start === this.regions.chime[0] || v.start === this.regions.slide[0]
          || v.door
        const level = v.level * (wall ? 1 - .26*cab - .17*outside - .32*this.front : 1)
        v.mix(data, left, right, offset, size, t, ratio, level, v.pitch, v.pan * (1-.6*window))
      }
    }
  }

  traction(left, right, offset, size, dt) {
    const { speed, power, brake, outside, cab, opening, tunnel } = this
    const [diameter, gear, cycles, lowBand, highBand, transition, gain] = this.stock
    const fs = this.rate, inv = 1 / fs
    const progress = unit(speed/22)
    const moving = ramp(.2, 4, speed)
    const regeneration = this.goal?.regen===undefined ? unit(brake*1.2) * ramp(.9, 3, speed) : this.regen
    const torque = power + .75 * regeneration
    const wheelHz = speed / (Math.PI * diameter)
    const rotor = wheelHz * gear
    const drive = this.drive
    const drift = (power - regeneration) * (cycles === 2 && !drive?.synchronous ? 2.25 : 0)
    // A linear-motor train has no gear mesh. For the rotating machines the
    // electrical and mechanical orders follow wheel speed independently.
    const motorHz = this.linear ? speed*6.8 + 3.7*torque : Math.max(0, rotor*cycles + drift)
    const motorStep = motorHz * inv
    const meshStep = rotor * 14 * inv
    const lowStep = lowBand * (1 + speed * (this.code === 'A' ? .073 : .012)) * inv
    const highStep = highBand * (1 + speed * .0104) * inv
    const swap = ramp(transition-.29, transition+.29, speed)
    const asynchronous = 1-ramp(8.8,13.8,speed)
    const housing = (.033 * torque + .004 * moving) * gain * ramp(9, 32, motorHz)
    const magnetic = (.018 + .006*(cycles === 2 ? 1 : 0)) * torque * asynchronous * gain
    const mesh = this.linear ? 0 : (.009 + .015*torque) * moving * (.74 + .26*outside)
    const bass = this.levitated ? 0 : moving * (.31 + .83*progress) * (.88 + .21*tunnel)
    const tread = this.tyres ? moving*(.042+.096*progress) : 0
    const hum = .0048 * (1-.58*outside)
    const seal = 4 * opening * (1 - opening)
    const friction = this.levitated || this.tyres ? 0 : ramp(.15, 1.15, speed)*(1-ramp(2,6,speed))*(this.goal?.air===undefined ? unit(brake) : this.air)
    const doorStep = (264 + 133*seal) * inv
    const lockStep = (1655 + 46*speed + 23*sin(this.liveTime*.87)) * inv
    const creak = .13*Math.abs(this.sway)*ramp(.8,7,speed)*(1-.8*outside)*(.62+.38*sin(1.15*this.liveTime))
    const airborne = progress*progress * (.006 + outside*.016)
    const impactDecay = Math.exp(-inv*21), ringDecay = Math.exp(-inv*58)
    const inertia = 1 - Math.exp(-inv * TAU * 118)
    const lower = 1 - Math.exp(-inv * TAU * 36)
    const rattle = 1 - Math.exp(-inv * TAU * 1460)
    const toneFlutter = .32 + .68 * sin(this.liveTime * .88)**2
    const phaseDelta = (motorStep - this.lastNote) / size
    const wheels = wheelHz * inv
    const converter = (.95 + .29*outside - .1*cab - .3*this.front) * this.motorLevel
    if (drive) drive.prepare(this,power,regeneration,converter)
    const flutterRate = drive ? drive.color : .002
    for (let i = offset, end = offset + size; i < end; i++) {
      const noise = this.random()
      const other = this.random()
      this.bass += lower * (noise - this.bass)
      this.floor += inertia * (noise - this.floor)
      this.contact += rattle * (noise - this.contact)
      this.flutter += flutterRate * (other - this.flutter)
      this.wheel += wheels
      this.phase += (this.lastNote += phaseDelta)
      this.secondary += motorStep * 1.0039 + .41*inv
      this.mesh += meshStep
      this.metal += 583*inv
      this.fan += 49.97*inv
      this.auxiliary += doorStep
      this.whistle += lockStep * (1 + this.flutter * .22)
      if (this.wheel >= 1) this.wheel--
      if (this.phase >= 1) this.phase--
      if (this.secondary >= 1) this.secondary--
      if (this.mesh >= 1) this.mesh--
      if (this.metal >= 1) this.metal--
      if (this.fan >= 1) this.fan--
      if (this.auxiliary >= 1) this.auxiliary--
      if (this.whistle >= 1) this.whistle--
      const rotorWobble = .027*sin(this.wheel) + this.flutter*.37
      const p = this.phase + .024 * this.flutter
      let motor, far
      if (drive) {
        motor = drive.sample(this,p,rotorWobble)
        far = drive.far
      } else {
        this.inverter += lowStep * (1 + .043*this.flutter)
        this.hf += highStep * (1 + .027*this.flutter)
        if (this.inverter >= 1) this.inverter--
        if (this.hf >= 1) this.hf--
        const poles = (sin(p*2) + .53*sin(p*4 + .14) + .4*sin(p*6) + .19*sin(this.secondary*6))
        far = housing*(sin(this.secondary*2) + .55*sin(this.secondary*4))
        const pwm = smooth(sin(this.inverter), sin(this.hf), swap)
        const inverter = magnetic * pwm * (.82 + .79*sin(3*p) + .26*sin(6*p))
        const gearSound = mesh * (sin(this.mesh + rotorWobble) + .32*sin(2*this.mesh - rotorWobble)) * (1 + .2*sin(this.wheel*4))
        motor = converter * (housing*poles + inverter + gearSound)
      }
      const bogie = (this.floor - this.bass) * bass * (1+.097*sin(this.wheel*2)) + tread*(this.contact-this.floor)
      const wheelImpact = this.impact * (.83*(this.floor-this.bass) + .16*this.contact)
        + this.ringing * (.045*sin(this.metal) + .024*sin(3*this.metal) + .041*noise)
      this.impact *= impactDecay
      this.ringing *= ringDecay
      const fan = hum * (sin(this.fan) + .64*sin(2*this.fan) + .47*sin(3*this.fan))
      const servo = seal * (.008*sin(this.auxiliary) + .014*this.contact)
      const brakeTone = .011*friction*toneFlutter*(sin(this.whistle)+.23*sin(this.whistle*2 + rotorWobble))
      const body = creak*(this.contact-this.floor)
      const center = fan + bogie + wheelImpact + servo + brakeTone + body
      left[i] += center + motor + airborne*noise + .23*far
      right[i] += center + .84*motor + airborne*other + .43*far
    }
    this.liveTime += dt
  }

  render(left, right, offset = 0, size = left.length - offset) {
    left.fill(0, offset, offset + size)
    right.fill(0, offset, offset + size)
    if (this.disposed || !this.started || !this.samples) return
    const g = this.goal
    const dt = size / this.rate
    const paused = g.paused || this.sinceFrame > .85
    this.sinceFrame += dt
    if (this.derailment) {
      if (paused) this.derailment.paused = true
      this.derailment.render(this,left,right,offset,size)
      return
    }
    const volume = paused ? 0 : 1.12*unit(g.volume)
    this.level = smooth(this.level, volume, 1 - Math.exp(-dt * 118))
    if (!volume && this.level < .00001) this.level = 0
    if (paused && !this.level) return
    const fast = 1 - Math.exp(-dt * 27)
    const slow = 1 - Math.exp(-dt * 7)
    this.speed = smooth(this.speed, g.speed, fast)
    this.power = smooth(this.power, g.power, 1 - Math.exp(-dt * 9))
    this.brake = smooth(this.brake, g.brake, 1 - Math.exp(-dt * 13))
    if (g.regen !== undefined) {
      this.regen = smooth(this.regen, g.cutOut ? 0 : unit(g.regen*1.7), fast)
      this.air = smooth(this.air, .52*g.air + .48*unit((g.cylinder??g.air*360)/360), fast)
      this.motorLevel = smooth(this.motorLevel, g.motor===false ? .69 : 1.13, slow)
    }
    this.opening = smooth(this.opening, g.doors, fast)
    this.tunnel = smooth(this.tunnel, g.tunnel, slow)
    this.station = smooth(this.station, g.station, slow)
    this.steer = smooth(this.steer, g.curve, slow)
    this.outside = smooth(this.outside, +(g.camera === 'front' || g.camera === 'exterior'), slow)
    this.front = smooth(this.front, +(g.camera === 'front'), slow)
    this.cab = smooth(this.cab, +(g.camera === 'cab'), slow)
    this.window = smooth(this.window, +(g.camera === 'window'), slow)
    const rate = Math.max(.1, g.rate)
    const correction = this.error*fast
    this.error -= correction
    const next = this.position + Math.max(0, this.speed*dt*rate + correction)
    this.joints(this.position, next, this.speed, rate)
    this.turnouts(this.position, next, this.speed, rate)
    this.sway = smooth(this.sway, this.turning, 1 - Math.exp(-dt * 5))
    this.position = next
    this.recordings(left, right, offset, size)
    this.traction(left, right, offset, size, dt)
    if (g.pump !== undefined) this.compressor(left, right, offset, size, dt, rate)
    if (this.buzzerAt!==-Infinity) this.buzzer(left,right,offset,size,paused?0:rate)
    this.space.process(left, right, offset, size, this.tunnel, this.station, this.outside, this.opening, this.level, this.code.startsWith('K'))
    if (!paused) this.time += dt * rate
  }
}

function clampCurve(radiansPerMetre) {
  return Math.min(1, Math.max(-1, radiansPerMetre * 245))
}

if (typeof AudioWorkletProcessor !== 'undefined') {
  class RailProcessor extends AudioWorkletProcessor {
    constructor(options) {
      super()
      this.mixer = new RailMixer(sampleRate, options.processorOptions)
      this.port.onmessage = event => this.mixer.receive(event.data)
    }
    process(_inputs, outputs) {
      if (this.mixer.disposed) return false
      this.mixer.render(outputs[0][0], outputs[0][1])
      return true
    }
  }
  registerProcessor('tokyo-rail', RailProcessor)
}
