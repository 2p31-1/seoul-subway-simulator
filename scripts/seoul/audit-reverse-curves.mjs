// scripts/seoul/audit-reverse-curves.mjs
//
// Diagnostic tool — full-network reverse-curve (S-curve) candidate survey.
// Outputs candidate JSON + summary to native/metal/target/reverse/ by default.
//
// Usage:
//   node scripts/seoul/audit-reverse-curves.mjs [options] [KEY ...]
//
// Options:
//   --services              include web timetable service variants
//   --out <dir>             output directory (default: native/metal/target/reverse)
//   --r-noise <m>           radius; |curvature| < 1/r-noise → treated as straight (default: 5000)
//   --window <m>            heading-diff half-window for extra smoothing if >14m (default: 10)
//   --min-angle <deg>       minimum cumulative arc angle to retain (default: 1.0)
//   --merge-gap <m>         merge same-sign arcs with gap ≤ this (default: 6)
//   --max-gap <m>           maximum gap between opposite-sign arcs to form an S (default: 200)
//   --sharp-angle <deg>     minimum smaller-arc angle for 'sharp' class (default: 4)
//   --sharp-gap <m>         gap ≤ this qualifies for sharp regardless of other conditions (default: 40)
//   --sharp-radius <m>      min-radius < this qualifies for sharp (default: 300)
//   --sharp-length <m>      total S length < this qualifies for sharp (default: 120)
//   --moderate-angle <deg>  minimum smaller-arc angle for 'moderate' class (default: 2)
//
// Output files in --out dir:
//   params.json      — run parameters and thresholds
//   candidates.json  — array of S-curve candidate objects
//   summary.json     — route-level counts, per-line aggregates, totals
//   summary.md       — human-readable table with top-15 sharp list
//
// candidates.json element schema:
//   {id, key, title, dir, variant:'metal'|'service', serviceType, train,
//    class:'sharp'|'moderate'|'gentle', onlyBefore:bool,
//    d:{start,end,center}, lengthM, gapM,
//    arcs:[{sign:+1|-1, dStart, dEnd, turnDeg, minRadiusM, lengthM}],
//    before:{present, arcs:[...]|null, turnDeg, minRadiusM},
//    maxOffsetM,
//    at:{x,y,z},
//    between:{prev:{code,name,d}, next:{code,name,d}|null, fraction},
//    nearest:{code,name,distM,inPlatform},
//    ground:'underground'|'surface'|'mixed', water:bool}
//
// This tool produces diagnostic candidates only. Labels are descriptive
// classifications, not error designations. Normal crossovers, switches,
// and station approaches may also appear as candidates.

import { readFileSync, readdirSync, mkdirSync, writeFileSync } from 'node:fs'
import { gunzipSync } from 'node:zlib'
import { execSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'
import { join, resolve, dirname } from 'node:path'

import db from '../../native/assets/data/seoul.json' with { type: 'json' }
import { Course } from '../../src/course.ts'
import { departure, routes } from '../../src/seoul/network.ts'
import { guroLocal } from '../../src/seoul/guro-profile.ts'

const __filename = fileURLToPath(import.meta.url)
const __dirname = dirname(__filename)
const ROOT = resolve(__dirname, '../..')

// ─── CLI args ─────────────────────────────────────────────────────────────────
const argv = process.argv.slice(2)
function optNum(flag, def) {
  const i = argv.indexOf(flag)
  return i >= 0 ? Number(argv[i + 1]) : def
}
function optStr(flag, def) {
  const i = argv.indexOf(flag)
  return i >= 0 ? argv[i + 1] : def
}
// Keys that follow --out are not route keys
const outIdx = argv.indexOf('--out')
const selectedKeys = argv.filter((a, i) => !a.startsWith('--') && (outIdx < 0 || i !== outIdx + 1))
function selected(key) { return !selectedKeys.length || selectedKeys.includes(key) }

const SERVICES    = argv.includes('--services')
const OUT_DIR     = resolve(ROOT, optStr('--out', 'native/metal/target/reverse'))
const R_NOISE     = optNum('--r-noise',       5000)  // m
const WINDOW_M    = optNum('--window',          10)  // m (extra smoothing if > internal ~14m span)
const MIN_ANGLE   = optNum('--min-angle',      1.0)  // deg
const MERGE_GAP   = optNum('--merge-gap',        6)  // m
const MAX_GAP     = optNum('--max-gap',        200)  // m
const SHARP_ANGLE = optNum('--sharp-angle',      4)  // deg
const SHARP_GAP   = optNum('--sharp-gap',       40)  // m
const SHARP_RADIUS= optNum('--sharp-radius',   300)  // m
const SHARP_LENGTH= optNum('--sharp-length',   120)  // m
const MOD_ANGLE   = optNum('--moderate-angle',   2)  // deg

const STEP = 2          // metres between samples (matches Course internal STEP)
const RAD2DEG = 180 / Math.PI
const CURV_NOISE = 1 / R_NOISE  // rad/m noise floor

const thresholds = {
  rNoiseM: R_NOISE, windowM: WINDOW_M,
  minAngleDeg: MIN_ANGLE, mergeGapM: MERGE_GAP, maxGapM: MAX_GAP,
  sharpAngleDeg: SHARP_ANGLE, sharpGapM: SHARP_GAP,
  sharpRadiusM: SHARP_RADIUS, sharpLengthM: SHARP_LENGTH,
  moderateAngleDeg: MOD_ANGLE
}

// ─── Git HEAD ─────────────────────────────────────────────────────────────────
let gitHead = 'unknown'
try { gitHead = execSync('git rev-parse HEAD', { cwd: ROOT }).toString().trim() } catch {}

// ─── Curvature extraction ─────────────────────────────────────────────────────
// Course.curvature(d) uses ±7-sample window (±14 m span at STEP=2m).
// If WINDOW_M > 14, we additionally average over the requested span.
function extractCurvatures(c) {
  const dStart = STEP * 2
  const dEnd   = c.length - STEP * 2
  const samples = []
  for (let d = dStart; d <= dEnd; d += STEP) {
    samples.push(c.curvature(d))
  }
  const halfW = Math.round(WINDOW_M / STEP / 2)
  if (halfW > 7) {
    const raw = samples.slice()
    for (let i = 0; i < raw.length; i++) {
      let sum = 0, cnt = 0
      for (let h = -halfW; h <= halfW; h++) {
        const j = i + h
        if (j >= 0 && j < raw.length) { sum += raw[j]; cnt++ }
      }
      samples[i] = sum / cnt
    }
  }
  // Return paired {d, curv} objects
  const dBase = dStart
  return samples.map((curv, i) => ({ d: dBase + i * STEP, curv }))
}

// ─── Arc detection ────────────────────────────────────────────────────────────
function detectArcs(samples) {
  // 1. Assign signs
  const pts = samples.map(({ d, curv }) => ({
    d,
    sign: curv >  CURV_NOISE ?  1 :
          curv < -CURV_NOISE ? -1 : 0,
    absC: Math.abs(curv)
  }))

  // 2. Group consecutive same-sign non-zero runs into raw arcs
  const rawArcs = []
  let i = 0
  while (i < pts.length) {
    if (pts[i].sign === 0) { i++; continue }
    const sign = pts[i].sign
    const run = []
    while (i < pts.length && pts[i].sign === sign) { run.push(pts[i]); i++ }
    const dStart = run[0].d
    const dEnd   = run[run.length - 1].d
    const turnDeg    = run.reduce((s, p) => s + p.absC * STEP, 0) * RAD2DEG
    const maxAbsC    = run.reduce((m, p) => Math.max(m, p.absC), 0)
    const minRadiusM = maxAbsC > 1e-9 ? 1 / maxAbsC : Infinity
    rawArcs.push({ sign, dStart, dEnd, turnDeg, minRadiusM, lengthM: dEnd - dStart })
  }

  // 3. Merge same-sign arcs separated by a gap <= MERGE_GAP
  let arcs = rawArcs
  let changed = true
  while (changed) {
    changed = false
    const merged = []
    let j = 0
    while (j < arcs.length) {
      const a = arcs[j]
      if (j + 1 < arcs.length) {
        const b = arcs[j + 1]
        if (a.sign === b.sign && b.dStart - a.dEnd <= MERGE_GAP) {
          merged.push({
            sign: a.sign,
            dStart: a.dStart,
            dEnd: b.dEnd,
            turnDeg: a.turnDeg + b.turnDeg,
            minRadiusM: Math.min(a.minRadiusM, b.minRadiusM),
            lengthM: b.dEnd - a.dStart
          })
          j += 2; changed = true; continue
        }
      }
      merged.push(a); j++
    }
    arcs = merged
  }

  // 4. Filter arcs with cumulative angle < MIN_ANGLE
  return arcs.filter(a => a.turnDeg >= MIN_ANGLE)
}

// ─── S-candidate (reverse curve) detection ────────────────────────────────────
function detectSCandidates(arcs) {
  if (arcs.length < 2) return []
  const candidates = []
  let i = 0
  while (i < arcs.length - 1) {
    const a0 = arcs[i], a1 = arcs[i + 1]
    if (a0.sign !== 0 && a1.sign !== 0 && a0.sign !== a1.sign) {
      const gap01 = a1.dStart - a0.dEnd
      if (gap01 <= MAX_GAP) {
        // Build chain: extend with additional alternating arcs
        const chain = [a0, a1]
        let j = i + 2
        while (j < arcs.length) {
          const prev = chain[chain.length - 1]
          const next = arcs[j]
          if (next.sign !== prev.sign && next.sign !== 0 &&
              next.dStart - prev.dEnd <= MAX_GAP) {
            chain.push(next); j++
          } else break
        }

        const dStart = chain[0].dStart
        const dEnd   = chain[chain.length - 1].dEnd
        const dCenter= (dStart + dEnd) / 2
        const gapM   = chain[1].dStart - chain[0].dEnd
        const lengthM= dEnd - dStart
        const minTurn= chain.reduce((m, a) => Math.min(m, a.turnDeg), Infinity)
        const minRad = chain.reduce((m, a) => Math.min(m, a.minRadiusM), Infinity)

        // Classification
        let cls
        if (minTurn >= SHARP_ANGLE &&
            (gapM <= SHARP_GAP || minRad < SHARP_RADIUS || lengthM < SHARP_LENGTH)) {
          cls = 'sharp'
        } else if (minTurn >= MOD_ANGLE) {
          cls = 'moderate'
        } else {
          cls = 'gentle'
        }

        candidates.push({ dStart, dEnd, dCenter, gapM, lengthM, arcs: chain, class: cls })
        i = j - 1  // skip consumed chain (i++ at end → i = j)
      }
    }
    i++
  }
  return candidates
}

// ─── Ground classification ─────────────────────────────────────────────────────
function groundType(c, dStart, dEnd) {
  let ug = 0, sf = 0
  for (let d = dStart; d <= dEnd + 0.01; d += STEP) {
    if (c.tunnel(d)) ug++; else sf++
  }
  if (ug === 0) return 'surface'
  if (sf === 0) return 'underground'
  return 'mixed'
}

// ─── Water check ───────────────────────────────────────────────────────────────
function isWater(c, dStart, dEnd) {
  if (!c.track.water?.length) return false
  return c.track.water.some(([a, b]) => dEnd >= a && dStart <= b)
}

// ─── Position info (station context) ──────────────────────────────────────────
function positionInfo(c, dCenter) {
  // prev = station with largest d <= dCenter; next = station after prev
  const prev = c.before(dCenter)
  const nextSt = prev.index + 1 < c.stations.length ? c.stations[prev.index + 1] : null
  const fraction = nextSt
    ? Math.max(0, Math.min(1, (dCenter - prev.d) / (nextSt.d - prev.d)))
    : 1

  const nearest = c.nearest(dCenter)
  const inPlatform = Math.abs(nearest.d - dCenter) <= nearest.half

  return {
    at: c.frame(dCenter),
    between: {
      prev: { code: prev.stop.code, name: prev.stop.name, d: prev.d },
      next: nextSt ? { code: nextSt.stop.code, name: nextSt.stop.name, d: nextSt.d } : null,
      fraction
    },
    nearest: {
      code: nearest.stop.code,
      name: nearest.stop.name,
      distM: Math.abs(nearest.d - dCenter),
      inPlatform
    }
  }
}

// ─── Cross-reference before-correction candidates ─────────────────────────────
function crossRefBefore(scBefore, dStart, dEnd) {
  const matching = scBefore.filter(sb => sb.dEnd >= dStart && sb.dStart <= dEnd)
  if (!matching.length) return { present: false, arcs: null, turnDeg: null, minRadiusM: null }
  const allArcs = matching.flatMap(sb => sb.arcs)
  const turnDeg    = allArcs.reduce((s, a) => s + a.turnDeg, 0)
  const minRadiusM = allArcs.reduce((m, a) => Math.min(m, a.minRadiusM), Infinity)
  return {
    present: true,
    arcs: allArcs.map(a => ({ sign: a.sign, dStart: a.dStart, dEnd: a.dEnd,
      turnDeg: a.turnDeg, minRadiusM: a.minRadiusM, lengthM: a.lengthM })),
    turnDeg, minRadiusM
  }
}

// ─── Max horizontal offset between before and after correction ────────────────
function maxOffset(cBefore, cAfter, dStart, dEnd) {
  let max = 0
  for (let d = dStart; d <= dEnd + 0.01; d += STEP) {
    const p = cBefore.frame(d), q = cAfter.frame(d)
    const off = Math.hypot(p.x - q.x, p.z - q.z)
    if (off > max) max = off
  }
  return max
}

// ─── Arc serialiser ───────────────────────────────────────────────────────────
function serArc(a) {
  return { sign: a.sign, dStart: a.dStart, dEnd: a.dEnd,
    turnDeg: a.turnDeg, minRadiusM: a.minRadiusM, lengthM: a.lengthM }
}

// ─── Route generator (Metal convention) ──────────────────────────────────────
function* journeys() {
  for (const [key, [title]] of Object.entries(routes)) {
    if (!selected(key)) continue
    const base = db[key === 'K9X' ? 'K9' : key]
    for (const dir of [1, -1]) {
      const start = dir > 0 ? 0 : base.stops.length - 1
      yield { key, title, dir, start, variant: 'metal', serviceType: null, train: null, booking: undefined }
    }
  }
  if (!SERVICES) return
  const svcUrl = new URL('../../native/assets/data/service/', import.meta.url)
  const seen = new Set()
  for (const file of readdirSync(fileURLToPath(svcUrl)).filter(f => f.endsWith('.bin')).sort()) {
    const runs = JSON.parse(gunzipSync(readFileSync(fileURLToPath(new URL(file, svcUrl)))))
    for (const run of runs) {
      const [, type, key, dir, stops] = run
      if (!selected(key) || (type === '일반' && !guroLocal({ run }))) continue
      const branch = key === 'Kd' && stops.some(([idx]) => db[key].stops[idx][1] === '오이도')
      const pass   = key.startsWith('Kc') && stops.some(([idx, arr], j) =>
        j > 0 && !arr && db[key].stops[idx][0] === 'K119')
      const id = JSON.stringify([key, type, dir, branch, pass])
      if (seen.has(id)) continue
      seen.add(id)
      const title = routes[key]?.[0] ?? key
      yield {
        key, title, dir, start: stops[0][0],
        variant: 'service', serviceType: type, train: run[0],
        booking: { run, runs: [], day: Number(file.at(-5)), at: 0 }
      }
    }
  }
}

// ─── Main loop ────────────────────────────────────────────────────────────────
const candidates  = []
const routeResults= []
let totalErrors   = 0
let routeIdx      = 0

for (const { key, title, dir, start, variant, serviceType, train, booking } of journeys()) {
  routeIdx++
  process.stdout.write(`[${routeIdx}] ${key} dir=${dir >= 0 ? '+1' : '-1'} ${variant}${serviceType ? ' ' + serviceType : ''}\n`)

  let c, cBefore
  try {
    const { tracks, plan } = departure(db, key, start, dir, booking)
    cBefore = new Course(plan.line, dir, tracks, { smoothCurves: false })
    c       = new Course(plan.line, dir, tracks)
  } catch (err) {
    process.stdout.write(`  ERROR: ${err.message}\n`)
    routeResults.push({
      key, title, dir, variant, serviceType, train, lengthM: 0,
      counts: { sharp: 0, moderate: 0, gentle: 0, onlyBefore: 0, underground: 0, surface: 0, mixed: 0 },
      before: { sharp: 0, moderate: 0, gentle: 0 },
      error: err.message
    })
    totalErrors++
    continue
  }

  // Extract and detect for both after-correction and before-correction
  const samplesAfter  = extractCurvatures(c)
  const samplesBefore = extractCurvatures(cBefore)
  const arcsAfter  = detectArcs(samplesAfter)
  const arcsBefore = detectArcs(samplesBefore)
  const scAfter  = detectSCandidates(arcsAfter)
  const scBefore = detectSCandidates(arcsBefore)

  const counts = { sharp: 0, moderate: 0, gentle: 0, onlyBefore: 0, underground: 0, surface: 0, mixed: 0 }
  const beforeCounts = { sharp: 0, moderate: 0, gentle: 0 }

  // ── After-correction candidates ──
  for (const sc of scAfter) {
    const { dStart, dEnd, dCenter, gapM, lengthM, arcs: scArcs, class: cls } = sc
    const pos    = positionInfo(c, dCenter)
    const ground = groundType(c, dStart, dEnd)
    const water  = isWater(c, dStart, dEnd)
    const before = crossRefBefore(scBefore, dStart, dEnd)
    const maxOff = maxOffset(cBefore, c, dStart, dEnd)

    counts[cls]++
    counts[ground]++

    const idSuffix = variant === 'service'
      ? `svc_${serviceType ?? ''}_${train ?? ''}`.replace(/\s+/g, '_')
      : 'metal'
    candidates.push({
      id: `${key}_d${dir > 0 ? 'fwd' : 'bwd'}_${Math.round(dStart)}_${idSuffix}`,
      key, title, dir, variant, serviceType, train,
      class: cls, onlyBefore: false,
      d: { start: dStart, end: dEnd, center: dCenter },
      lengthM, gapM,
      arcs: scArcs.map(serArc),
      before,
      maxOffsetM: maxOff,
      at: { x: pos.at.x, y: pos.at.y, z: pos.at.z },
      between: pos.between,
      nearest: pos.nearest,
      ground, water
    })
  }

  // ── Before-correction-only candidates ──
  for (const sb of scBefore) {
    const overlaps = scAfter.some(sc => sc.dEnd >= sb.dStart && sc.dStart <= sb.dEnd)
    if (overlaps) continue

    const { dStart, dEnd, dCenter, gapM, lengthM, arcs: sbArcs, class: cls } = sb
    const pos    = positionInfo(c, dCenter)   // use corrected course for position
    const ground = groundType(cBefore, dStart, dEnd)
    const water  = isWater(cBefore, dStart, dEnd)
    const maxOff = maxOffset(cBefore, c, dStart, dEnd)

    counts.onlyBefore++
    beforeCounts[cls]++

    const idSuffix = variant === 'service'
      ? `svc_${serviceType ?? ''}_${train ?? ''}`.replace(/\s+/g, '_')
      : 'metal'
    candidates.push({
      id: `${key}_d${dir > 0 ? 'fwd' : 'bwd'}_${Math.round(dStart)}_before_${idSuffix}`,
      key, title, dir, variant, serviceType, train,
      class: cls, onlyBefore: true,
      d: { start: dStart, end: dEnd, center: dCenter },
      lengthM, gapM,
      arcs: sbArcs.map(serArc),
      before: {
        present: true,
        arcs: sbArcs.map(serArc),
        turnDeg: sbArcs.reduce((s, a) => s + a.turnDeg, 0),
        minRadiusM: sbArcs.reduce((m, a) => Math.min(m, a.minRadiusM), Infinity)
      },
      maxOffsetM: maxOff,
      at: { x: pos.at.x, y: pos.at.y, z: pos.at.z },
      between: pos.between,
      nearest: pos.nearest,
      ground, water
    })
  }

  routeResults.push({
    key, title, dir, variant, serviceType, train,
    lengthM: c.length,
    counts,
    before: beforeCounts
  })
}

// ─── Aggregations ──────────────────────────────────────────────────────────────
const totals = { sharp: 0, moderate: 0, gentle: 0, onlyBefore: 0, underground: 0, surface: 0, mixed: 0 }
for (const r of routeResults) {
  if (r.error) continue
  for (const k of Object.keys(totals)) totals[k] += r.counts[k] ?? 0
}

const perLineMap = {}
for (const r of routeResults) {
  if (!perLineMap[r.key]) {
    perLineMap[r.key] = { key: r.key, title: r.title,
      counts: { sharp: 0, moderate: 0, gentle: 0, onlyBefore: 0 } }
  }
  if (!r.error) {
    for (const k of ['sharp', 'moderate', 'gentle', 'onlyBefore'])
      perLineMap[r.key].counts[k] += r.counts[k]
  }
}
const perLine = Object.values(perLineMap)

// ─── params.json ──────────────────────────────────────────────────────────────
const params = {
  tool: 'audit-reverse-curves',
  version: '1.0.0',
  generatedAt: new Date().toISOString(),
  command: process.argv,
  gitHead,
  thresholds,
  sampling: {
    stepM: STEP,
    curvatureSource: `Course.curvature(d) — internal ±${7 * STEP}m heading span`,
    extraWindowNote: WINDOW_M > 14
      ? `Additional ±${Math.round(WINDOW_M / STEP / 2)}-sample averaging applied (--window ${WINDOW_M})`
      : `--window ${WINDOW_M} < internal 14 m span; Course curvature used as-is`
  },
  notes: [
    'Diagnostic candidates only — not error designations.',
    'Normal crossovers, switches, and station approaches may appear.',
    'Labels (sharp/moderate/gentle) are descriptive classifications.',
    'Cross-reference with source PBF is handled separately.'
  ],
  omissions: [
    'lon/lat coordinates omitted — no projection utility found in codebase; PBF cross-reference by separate team'
  ]
}

// ─── summary.json ─────────────────────────────────────────────────────────────
const summary = { params, routes: routeResults, perLine, totals }

// ─── summary.md ───────────────────────────────────────────────────────────────
function buildMarkdown() {
  const lines = []
  lines.push('# Reverse Curve (S-curve) Diagnostic Survey\n')
  lines.push(`Generated: ${params.generatedAt}  `)
  lines.push(`Git HEAD: \`${gitHead}\`  `)
  lines.push(`Total routes processed: ${routeResults.length} (${totalErrors} errors)\n`)
  lines.push('> **Diagnostic candidates only** — not error designations. Normal switches and station approaches may also appear.\n')
  lines.push(`Thresholds: \`${JSON.stringify(thresholds)}\`\n`)

  lines.push('## Per-Route Summary\n')
  lines.push('| Key | Dir | Variant | Length(m) | Sharp | Moderate | Gentle | OnlyBefore | Error |')
  lines.push('|-----|-----|---------|----------:|------:|---------:|-------:|-----------:|-------|')
  for (const r of routeResults) {
    const len = r.error ? '-' : Math.round(r.lengthM)
    const { sharp = '-', moderate = '-', gentle = '-', onlyBefore = '-' } = r.error ? {} : r.counts
    lines.push(`| ${r.key} | ${r.dir > 0 ? '+1' : '-1'} | ${r.variant} | ${len} | ${sharp} | ${moderate} | ${gentle} | ${onlyBefore} | ${r.error ?? ''} |`)
  }

  lines.push('\n## Per-Line Summary (all dirs + variants)\n')
  lines.push('| Key | Title | Sharp | Moderate | Gentle | OnlyBefore |')
  lines.push('|-----|-------|------:|---------:|-------:|-----------:|')
  for (const pl of perLine) {
    const c = pl.counts
    lines.push(`| ${pl.key} | ${pl.title} | ${c.sharp} | ${c.moderate} | ${c.gentle} | ${c.onlyBefore} |`)
  }

  lines.push('\n## Zero-Candidate Lines (after-correction)\n')
  const zeros = perLine.filter(pl => pl.counts.sharp + pl.counts.moderate + pl.counts.gentle === 0)
  if (zeros.length) {
    for (const pl of zeros) lines.push(`- **${pl.key}**: ${pl.title}`)
  } else {
    lines.push('(none)')
  }

  lines.push('\n## Totals\n')
  lines.push(`| Sharp | Moderate | Gentle | OnlyBefore | Underground | Surface | Mixed |`)
  lines.push(`|------:|---------:|-------:|-----------:|------------:|--------:|------:|`)
  lines.push(`| ${totals.sharp} | ${totals.moderate} | ${totals.gentle} | ${totals.onlyBefore} | ${totals.underground} | ${totals.surface} | ${totals.mixed} |`)

  lines.push('\n## Top 15 Sharp Candidates (after-correction)\n')
  const sharpList = candidates
    .filter(c => c.class === 'sharp' && !c.onlyBefore)
    .sort((a, b) => {
      const minTA = a.arcs.reduce((m, x) => Math.min(m, x.turnDeg), Infinity)
      const minTB = b.arcs.reduce((m, x) => Math.min(m, x.turnDeg), Infinity)
      return minTB - minTA
    })
    .slice(0, 15)

  if (sharpList.length) {
    lines.push('| # | Key | Dir | Between | d center(m) | MinArcTurn(°) | MinRadius(m) | Gap(m) | Ground |')
    lines.push('|---|-----|-----|---------|------------:|--------------:|-------------:|-------:|--------|')
    for (let n = 0; n < sharpList.length; n++) {
      const ca = sharpList[n]
      const between = ca.between.prev && ca.between.next
        ? `${ca.between.prev.name}→${ca.between.next.name} (${(ca.between.fraction * 100).toFixed(0)}%)`
        : ca.between.prev?.name ?? '-'
      const minTurn = ca.arcs.reduce((m, a) => Math.min(m, a.turnDeg), Infinity).toFixed(2)
      const minRad  = isFinite(ca.arcs.reduce((m, a) => Math.min(m, a.minRadiusM), Infinity))
        ? ca.arcs.reduce((m, a) => Math.min(m, a.minRadiusM), Infinity).toFixed(0) : '∞'
      const dirStr = ca.dir > 0 ? '+1' : '-1'
      lines.push(`| ${n + 1} | ${ca.key} | ${dirStr} | ${between} | ${Math.round(ca.d.center)} | ${minTurn} | ${minRad} | ${ca.gapM.toFixed(0)} | ${ca.ground} |`)
    }
  } else {
    lines.push('(none)')
  }

  return lines.join('\n')
}

// ─── Write output ─────────────────────────────────────────────────────────────
mkdirSync(OUT_DIR, { recursive: true })
writeFileSync(join(OUT_DIR, 'params.json'),     JSON.stringify(params,      null, 2))
writeFileSync(join(OUT_DIR, 'candidates.json'), JSON.stringify(candidates,  null, 2))
writeFileSync(join(OUT_DIR, 'summary.json'),    JSON.stringify(summary,     null, 2))
writeFileSync(join(OUT_DIR, 'summary.md'),      buildMarkdown())

// ─── stderr totals ────────────────────────────────────────────────────────────
const afterCount  = candidates.filter(c => !c.onlyBefore).length
const beforeCount = candidates.filter(c =>  c.onlyBefore).length
process.stderr.write(JSON.stringify({
  routes: routeResults.length,
  errors: totalErrors,
  candidatesAfterCorrection: afterCount,
  candidatesBeforeOnly: beforeCount,
  totals,
  outDir: OUT_DIR
}) + '\n')

process.stdout.write(`\nOutput: ${OUT_DIR}\n`)
process.stdout.write(`Candidates (after-correction): ${afterCount}  before-only: ${beforeCount}\n`)

if (totalErrors > 0) process.exitCode = 1
