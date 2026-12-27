// Plays every sound the page makes into one .wav and says how loud each is:
// node tools/play/hear.js <land> <file.wav> [only these...]
// Each has three seconds; the music and the place are not in it (they are
// what tools/listen is for), but how long the worker takes over them is said.
const fs=require('fs');const {start}=require('./lib');
(async()=>{const [land='0',file='/tmp/hear.wav',...only]=process.argv.slice(2);
const src=fs.readFileSync(__dirname+'/../../page/sound.js','utf8');
const table=src.slice(src.indexOf('const kinds = {'),src.indexOf('// Leather.'));
let names=[...table.matchAll(/^    (\w+)(?=:|,$)/gm)].map(m=>m[1]).filter(n=>n!=='for');
for(const on of ['stone','earth','grass','sand','snow','wood','water'])names.push('step-'+on+'-6','hoof-'+on+'-7');
names.push('ring3','wisp2','hum2','pick0-0','pick1-2','pick2-6','beacon1','beacon4','beacon6');
const touched=src.slice(src.indexOf('const TOUCH = {'),src.indexOf('const struck'));names.push(...[...touched.matchAll(/(\w+): \[/g)].map(m=>'touch-'+m[1]));
if(only.length)names=names.filter(n=>only.includes(n));
const g=await start('land='+land,[320,180]);
const got=await g.page.evaluate(async([names,GAP])=>{
  let T=0;const N=names.length;
  window.AudioContext=function(){const c=new OfflineAudioContext(2,48000*GAP*(N+2),48000);Object.defineProperty(c,'currentTime',{get:()=>T});Object.defineProperty(c,'state',{value:'running',writable:true});c.resume=async()=>{};window.off=c;return c};
  const took={};const w=stage.listener,post=w.postMessage.bind(w);let asked=0;
  Sound.volume({sound:0.6,music:0});Sound.start();
  const wait=ms=>new Promise(r=>setTimeout(r,ms));
  // One at a time, so that how long each takes can be told.
  const time=async(job,ready)=>{const t=performance.now();const p=new Promise(ok=>{const f=e=>{if(ready(e.data)){w.removeEventListener('message',f);ok()}};w.addEventListener('message',f)});post(job);await p;return Math.round(performance.now()-t)};
  await wait(1500);const land=+new URLSearchParams(location.search).get('land')||0;
  took.beacon=await time({job:'beacon',nth:1,land},d=>d.beacon);took.first=await time({job:'tune',mood:[0,2,0,0,0,0,0],blocks:25,land:9},d=>d.tune);
  let most=0,all=0;for(let i=0;i<60;i++){const t=await time({job:'tune',mood:[4,0,1,0,0,1,1],blocks:25,land:9},d=>d.tune);most=Math.max(most,t);all+=t}
  took.usual=(all/60).toFixed(1);took.most=most;
    for(let i=0;i<N;i++){T=i*GAP+0.2;const b=/^beacon(\d)/.exec(names[i]);if(b){Sound.lit=+b[1]-1;await time({job:'beacon',nth:+b[1],land},d=>d.beacon&&d.nth===+b[1]);await wait(60)}Sound.play(names[i],40)}
  const b=await off.startRendering(),l=b.getChannelData(0),r=b.getChannelData(1);
  const loud=names.map((n,i)=>{const a=Math.round(i*GAP*48000),e=a+GAP*48000;let p=0,best=0,sum=0;const W=4800;for(let k=a;k<e;k++){p=Math.max(p,Math.abs(l[k]),Math.abs(r[k]));sum+=(l[k]**2+r[k]**2)/2;if((k-a)%W===W-1){best=Math.max(best,sum/W);sum=0}}return [n,10*Math.log10(best+1e-9),20*Math.log10(p+1e-6)]});
  const s=new Int16Array(l.length*2);for(let i=0;i<l.length;i++){s[2*i]=Math.max(-1,Math.min(1,l[i]))*32767;s[2*i+1]=Math.max(-1,Math.min(1,r[i]))*32767}
  let t='';const u=new Uint8Array(s.buffer);for(let i=0;i<u.length;i+=32768)t+=String.fromCharCode(...u.subarray(i,i+32768));
  return {loud,took,wav:btoa(t)}},[names,3]);
const d=Buffer.from(got.wav,'base64'),h=Buffer.alloc(44);h.write('RIFF',0);h.writeUInt32LE(36+d.length,4);h.write('WAVEfmt ',8);h.writeUInt32LE(16,16);h.writeUInt16LE(1,20);h.writeUInt16LE(2,22);h.writeUInt32LE(48000,24);h.writeUInt32LE(192000,28);h.writeUInt16LE(4,32);h.writeUInt16LE(16,34);h.write('data',36);h.writeUInt32LE(d.length,40);
fs.writeFileSync(file,Buffer.concat([h,d]));
console.log('the worker takes (ms):',JSON.stringify(got.took),'(a quarter of a second of music at a time)');
for(const [n,a,p] of got.loud)console.log(n.padEnd(16),a.toFixed(1).padStart(6),'dB at its loudest tenth of a second, peak',p.toFixed(1));
await g.close()})().catch(e=>{console.log('FAIL',e);process.exit(1)});
