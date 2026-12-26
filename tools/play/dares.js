// node tools/play/dares.js 0 3 : runs the trials of lands 0 and 3 by itself,
// drives off the shades round a beacon, and sees off the great one, with the
// works in WORKS ('{"lantern":2}'), and says how each went.
(async()=>{const {start}=require('./lib');const only=(process.env.ONLY||'trials,keepers,great').split(',');
for(const L of process.argv.slice(2))for(const last of [false,true]){if(only.includes('great')?!last&&only.length<2:last)continue;const lit=last?Array(6).fill(true):[true,false,false,false,false,false];
const g=await start('land='+L,[640,360],{kept:{land:+L,told:{},lands:{[L]:{lit}},pack:{open:Array(6).fill(true),works:JSON.parse(process.env.WORKS||'{}'),glims:200}}});const P=g.page;
await P.evaluate(()=>{const S=stage;S.play.blind(true);window.evs=[];const D=1/30;let n=0;
 window.N=()=>[0,0,0,0,0,0,0,0,0];window.wrap=a=>Math.atan2(Math.sin(a),Math.cos(a));
 window.step=async w=>{const t=S.frame(D,w||N());evs.push(...t.events.filter(e=>!e.startsWith('sound')&&!e.startsWith('save')));if(++n%25===0)await new Promise(r=>setTimeout(r,0));return t};
 window.dist=b=>Math.hypot(b[0]-S.told.at[0],b[2]-S.told.at[1]);window.dir=b=>Math.atan2(b[0]-S.told.at[0],b[2]-S.told.at[1]);
 // (Twice: the second time on to the land that has come.)
 window.go=async(x,z)=>{for(let n=0;n<2;n++){S.play.put(x,z);for(let i=0,k=0;i<900&&(k<12||n<1&&i<150);i++){const t=S.frame(.004,N());if(t.ready)k++;await new Promise(r=>setTimeout(r,12))}}};
 window.press=async k=>{const w=N();w[k]=1;await step();await step(w);await step()};
});
const out=[];
if(!last&&only.includes('trials'))for(let k=0;k<3;k++)out.push(await P.evaluate(async k=>{const S=stage,c=S.plan.dares.courses[k];if(!c)return 'no trial '+k;
 await go(c.start[0],c.start[2]);await press(6);if(!S.told.parts.dares?.run)return c.by+' did not begin: '+S.told.prompt;
 let t=0,top=0,near=1e9,since=0,was;for(;t<400;t+=1/30){const r=S.told.parts.dares?.run;if(!r)break;const q=c.gates[Math.min(r.gate,c.gates.length-1)].at,w=N();
  if(c.by==='foot'){if(dist(q)<near-1){near=dist(q);since=0}else if(q!==was){was=q;near=dist(q);since=0}else since+=1/30;const v=dir(q)-S.told.view+(since>2.5&&since%2<1?1.3:0);w[0]=Math.sin(v);w[1]=Math.cos(v);w[5]=1;w[4]=since>1&&since%1<.1?1:0;if(since>12)since=0}
  else{const e=wrap(dir(q)-S.told.facing);w[0]=Math.max(-1,Math.min(1,e*2.2));
   if(c.by==='glider'){const dy=q[1]-1.4-S.told.up,d=dist(q),want=dy/Math.max(d,1);w[1]=want<-.22?Math.min(1,(-want-.12)*2.6):want>-.09?-1:0;w[5]=dy>6&&S.told.gusts>=1&&t%2<.1?1:0}
   else{w[1]=Math.abs(e)>1.2?.4:1;w[5]=1}}
  await step(w);top=Math.max(top,S.told.speed);if(S.told.way==='foot'&&c.by!=='foot'&&r.ready<=0&&t>5)break}
 const e=evs.splice(0),done=e.find(x=>x.startsWith('dares:done'));
 return `${c.by} ${done||'not finished at '+S.told.parts.dares?.run?.gate+' of '+c.gates.length+' as '+S.told.way+' after '+t.toFixed(0)+' s, '+Math.round(dist(c.gates[0].at))+' m from the first: '+e.join(' ')} missed ${e.filter(x=>x==='dares:missed').length}, top speed ${top.toFixed(1)}, ${e.filter(x=>x.startsWith('given')).join(' ')}`},k));
if(!last&&only.includes('keepers'))out.push('keepers: '+await P.evaluate(async()=>{const S=stage;S.ask('dares',{leave:1});let k=S.told.lit.findIndex(l=>!l),b=S.plan.beacons[k];await go(b[0]+20,b[2]);evs.splice(0);const l0=S.told.light;let t=0,seen=0,held=0,low=1e9;
 for(;t<90;t+=1/30){const n=S.told.parts.dares?.near,w=N();if(n){seen=1;const a=[n[0],0,n[1]];w[2]=wrap(dir(a)-S.told.view)*.3;if(dist(a)<13)w[8]=1;else{const v=dir(a)-S.told.view;w[0]=Math.sin(v);w[1]=Math.cos(v)}}else{if(dist(b)<3)break;const v=dir(b)-S.told.view;w[0]=Math.sin(v);w[1]=Math.cos(v)}await step(w);low=Math.min(low,S.told.light)}
 return `beacon ${k}, ${t.toFixed(0)} s, light from ${l0} at lowest ${low.toFixed(0)}, now ${S.told.light.toFixed(0)}: ${evs.splice(0).filter(e=>e.startsWith('dares')).join(' ')} prompt ${S.told.prompt}`}));
if(last)out.push('great: '+await P.evaluate(async()=>{const S=stage,A=S.plan.dares.arena;await go(A[0],A[2]);evs.splice(0);await press(6);let t=0,low=1e9;const hurts=()=>evs.filter(e=>e==='dares:hurt').length;
 for(;t<300;t+=1/30){const g=S.told.parts.dares?.great;if(!g)break;const w=N();
  if(g.torn){const a=[g.at[0],0,g.at[1]];w[2]=wrap(dir(a)-S.told.view)*.4;w[8]=1;if(dist(a)>9){w[1]=1}}
  else{const m=S.told.marks.find(m=>m.goal);if(m){w[0]=Math.sin(m.bearing);w[1]=Math.cos(m.bearing);w[5]=1;if(S.told.prompt?.includes('lamp'))w[6]=Math.round(t*30)%4===0?1:0}
   if(Math.round(t*30)%37<2)w[4]=1}
  await step(w);if(S.told.light>0)low=Math.min(low,S.told.light)}
 for(let i=0;i<20;i++)await step();const e=evs.splice(0);
 return `${t.toFixed(0)} s, hurt ${e.filter(x=>x==='dares:hurt').length}, light at lowest ${low.toFixed(0)}: ${e.filter(x=>/won|beaten|left|given|snuffed|phase|closed/.test(x)).join(' ')}`}));
console.log('LAND',L+'\n  '+out.join('\n  '),'\n ',await P.evaluate('stage.told.error'));await g.close()}
})().catch(e=>{console.log('FAIL',e);process.exit(1)})
