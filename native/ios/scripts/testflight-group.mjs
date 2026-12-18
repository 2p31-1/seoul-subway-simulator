// Give one uploaded iOS build to an internal TestFlight group.
//   node testflight-group.mjs <bundle ID> <version> <build> [--check]
// The app record also holds macOS builds, and a group with access to all
// builds cannot be limited to one platform. So each iOS build is added by
// itself, once App Store Connect has processed it.
// --check reports the state and changes nothing.
//
// ASC_KEY_ID, ASC_ISSUER_ID, ASC_KEY_PATH   App Store Connect API key
// TESTFLIGHT_GROUP                          name of the internal group
// TESTFLIGHT_NOTES                          "What to Test" text, set before testers get it
// TESTFLIGHT_WAIT                           minutes to wait (default 60)
import {createPrivateKey, sign} from 'node:crypto'
import {readFileSync} from 'node:fs'
import {homedir} from 'node:os'

const [bundle, version, number, flag] = process.argv.slice(2)
const {ASC_KEY_ID: kid, ASC_ISSUER_ID: iss, TESTFLIGHT_GROUP: name} = process.env
if (!bundle || !version || !number || !kid || !iss || !name) {
    console.error('Usage: ASC_KEY_ID= ASC_ISSUER_ID= TESTFLIGHT_GROUP= testflight-group.mjs <bundle ID> <version> <build> [--check]')
    process.exit(2)
}
const file = process.env.ASC_KEY_PATH || `${homedir()}/.appstoreconnect/private_keys/AuthKey_${kid}.p8`
const key = createPrivateKey(readFileSync(file))
const part = value => Buffer.from(JSON.stringify(value)).toString('base64url')

// Tokens last at most 20 minutes, so each request signs its own.
function token() {
    const now = Math.floor(Date.now() / 1000)
    const head = `${part({alg: 'ES256', kid, typ: 'JWT'})}.${part({iss, iat: now, exp: now + 300, aud: 'appstoreconnect-v1'})}`
    return `${head}.${sign('sha256', Buffer.from(head), {key, dsaEncoding: 'ieee-p1363'}).toString('base64url')}`
}
async function api(path, query = {}, body, method = body ? 'POST' : 'GET') {
    const url = new URL(`https://api.appstoreconnect.apple.com/v1/${path}`)
    for (const [k, v] of Object.entries(query)) url.searchParams.set(k, v)
    const answer = await fetch(url, {
        method,
        headers: {Authorization: `Bearer ${token()}`, 'Content-Type': 'application/json'},
        body: body && JSON.stringify(body),
    })
    const text = await answer.text()
    const data = text ? JSON.parse(text) : {}
    if (!answer.ok) throw Error(`${path}: ${answer.status} ${(data.errors ?? []).map(e => e.detail).join('; ')}`)
    return data
}
function only(list, what) {
    if (list.length !== 1) throw Error(`Expected one ${what}, found ${list.length}`)
    return list[0]
}

const app = only((await api('apps', {'filter[bundleId]': bundle})).data, `app ${bundle}`)
const group = only((await api('betaGroups', {'filter[app]': app.id, 'filter[name]': name})).data
    .filter(g => g.attributes.name === name), `group "${name}"`)
if (!group.attributes.isInternalGroup) throw Error(`"${name}" is not an internal group`)

const end = Date.now() + 60_000 * (process.env.TESTFLIGHT_WAIT || 60)
let build
for (;;) {
    build = (await api('builds', {
        'filter[app]': app.id,
        'filter[version]': number,
        'filter[preReleaseVersion.version]': version,
        'filter[preReleaseVersion.platform]': 'IOS',
    })).data[0]
    const state = build?.attributes.processingState ?? 'not listed yet'
    if (state === 'VALID') break
    if (state === 'INVALID' || state === 'FAILED') throw Error(`iOS ${version} (${number}): ${state}`)
    if (flag === '--check' || Date.now() > end) throw Error(`iOS ${version} (${number}) is not ready: ${state}`)
    await new Promise(next => setTimeout(next, 30_000))
}
const member = async () => (await api(`betaGroups/${group.id}/relationships/builds`, {limit: 200})).data
    .some(b => b.id === build.id)
const notes = process.env.TESTFLIGHT_NOTES
if (flag !== '--check' && notes) {
    const texts = (await api(`builds/${build.id}/betaBuildLocalizations`)).data
    for (const {id, type} of texts) {
        await api(`${type}/${id}`, {}, {data: {type, id, attributes: {whatsNew: notes}}}, 'PATCH')
    }
    if (!texts.length) await api('betaBuildLocalizations', {}, {data: {
        type: 'betaBuildLocalizations', attributes: {locale: 'ko', whatsNew: notes},
        relationships: {build: {data: {type: 'builds', id: build.id}}},
    }})
}
if (flag !== '--check' && !await member()) {
    await api(`betaGroups/${group.id}/relationships/builds`, {}, {data: [{type: 'builds', id: build.id}]})
}
const detail = (await api(`builds/${build.id}/buildBetaDetail`)).data.attributes.internalBuildState
console.log(`iOS ${version} (${number}): VALID, ${await member() ? 'in' : 'not in'} "${name}", ${detail}`)
