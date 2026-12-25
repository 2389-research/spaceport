// ABOUTME: Local workspace prototype with sample reports and no network or terminal access.
// ABOUTME: Keep each workspace's tab, scroll, decision and review state separate.
const $=s=>document.querySelector(s), $$=s=>[...document.querySelectorAll(s)];
const paths={
 terminal:'M4 4h16v16H4z M8 9l3 3-3 3m5 0h4', pulse:'M2 12h5l3-8 4 16 3-8h5',
 gear:'M12 3l3 2 4 0 1 4 2 3-2 3-1 4-4 0-3 2-3-2H5l-1-4-2-3 2-3 1-4h4z M16 12a4 4 0 1 1-8 0 4 4 0 1 1 8 0',
 folder:'M3 6a2 2 0 0 1 2-2h5l3 3h6a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z',
 down:'M6 9l6 6 6-6',right:'M9 6l6 6-6 6', left:'M15 6l-6 6 6 6',
 panel:'M3 4h18v16H3z M9 4v16', desktop:'M3 4h18v13H3zM8 21h8m-4-4v4',
 check:'M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0M7.5 12l3 3 6-6',
 wait:'M21 14a3 3 0 0 1-3 3h-8l-6 4v-4a3 3 0 0 1-2-3V7a3 3 0 0 1 3-3h13a3 3 0 0 1 3 3z M9 8a3 3 0 0 1 5 2l-2 1.5M12 14h.01',
 work:'M22 12a10 10 0 1 1-10-10M12 5v7l5 2',clock:'M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0M12 6v6l4 2',
 pin:'M3 5h7l2 2 2-2h7v14h-7l-2 2-2-2H3zM12 7v14M6 9h3M6 12h3M15 9h3M15 12h3',
 close:'M6 6l12 12M18 6L6 18', arrow:'M5 12h14m-6-6 6 6-6 6', branch:'M6 3v12m0 0a3 3 0 1 0 0 6 3 3 0 1 0 0-6M18 3a3 3 0 1 0 0 6 3 3 0 1 0 0-6M18 9c0 7-8 3-10 7',
 back:'M4 11h12a4 4 0 1 1 0 8h-2M9 6l-5 5 5 5', bolt:'M14 2L4 14h7l-1 8 10-12h-7z', eye:'M2 12q10-16 20 0-10 16-20 0M15 12a3 3 0 1 0-6 0 3 3 0 1 0 6 0'
};
function ic(name,size=16,color=''){return '<svg aria-hidden="true" class="'+color+'" width="'+size+'" height="'+size+'" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="'+paths[name]+'"/></svg>'}
function orbit(){
 let stars='',rays='';
 for(let i=1;i<90;i++)stars+='<circle cx="'+((i*173)%400)+'" cy="'+((i*i*41)%155)+'" r="'+(.45+i%5/5)+'" fill="#d4c4ff" opacity="'+(.15+i%7/11)+'"/>';
 for(let i=-9;i<=9;i++)rays+='<path d="M225 109 L'+(225+39*i)+' 176" stroke="#b99bff" opacity=".21"/>';
 return '<svg class="orbit" viewBox="0 0 400 160" preserveAspectRatio="xMidYMax meet" aria-hidden="true"><defs><radialGradient id="sky"><stop stop-color="#a269bf" stop-opacity=".6"/><stop offset="1" stop-color="#5a3876" stop-opacity="0"/></radialGradient><linearGradient id="sun" x2="0" y2="1"><stop stop-color="#ffdf9d"/><stop offset="1" stop-color="#f398a9"/></linearGradient></defs><ellipse cx="225" cy="103" rx="173" ry="106" fill="url(#sky)"/>'+stars+'<path d="M65 151Q163 -33 362 62M120 153Q270 21 400 94" fill="none" stroke="#d8b3ff" opacity=".29"/><circle cx="304" cy="43" r="4" fill="#ebd7ff"/><path d="M223 67a47 47 0 0 1 47 47h-94a47 47 0 0 1 47-47" fill="url(#sun)"/><path d="M175 100h99m-105 6h107m-107 5h107" stroke="#5e3f63" stroke-width="1.6"/><path d="M0 134L47 118 74 120 121 101 149 111 170 110 209 121 293 97 310 101 332 92 403 121V160H0Z" fill="#31283f"/><path d="M0 136L47 118 74 120 121 101 149 111 170 110 209 121 293 97 310 101 332 92 403 121" stroke="#b887c0" fill="none" opacity=".7"/><path d="M0 130L74 113 159 127 248 120 308 111 360 115 400 110V160H0Z" fill="#201c2d"/>'+rays+'<path d="M0 133h400M0 142h400M0 154h400" stroke="#a382d9" opacity=".2"/><path d="M110 49h14m-7-7v14m221 13h9m-4.5-4v8" stroke="#ffddc8"/></svg>'
}
const projects=[
 {name:'spaceport',summary:'The reconnect fix passed its tests. One decision is holding up the preview build.',question:'Should the preview wait for the Linux build?',context:'The macOS build passed. Linux is still running, and the release agent needs a decision before it can continue.',choices:['Wait for Linux','Prepare macOS only'],reply:['Waiting for the Linux build','Preparing the macOS preview'],tabs:[
 ['Preview build','Claude','Release checks','macOS build passed. Linux ARM tests are running.','release/preview'],
 ['Reconnect','Codex','Fixed reconnect after sleep','The original pane now reopens. All 18 reconnect tests passed.','fix/reconnect'],
 ['Keyboard','Claude','Restored the keyboard shortcuts','The shortcut map now preserves custom bindings. Six checks passed.','fix/keys'],
 ['Tab restore','Codex','Checking tab restore after a restart','12 of 16 scenarios passed. Testing split panes next.','test/restore']]},
 {name:'relay',summary:'The delivery report is ready. Two agents are still checking the new queue.',tabs:[
 ['Delivery','Codex','Verified delivery after a restart','All 24 messages arrived once. No duplicates appeared.','test/delivery'],
 ['Retry policy','Claude','Checking retry timing','Four of six network conditions passed.','test/retry'],
 ['Queue limits','Codex','Measuring queue depth','Processing the final sample of 500 messages.','perf/queue']]}
];
let w,states,sc,pinned,drawer,hideSide,modal,all,zoomWidth,compare=false;
const state=()=>states[w], project=()=>projects[w], unavailable=()=>['denied','error','loading','offline'].includes(sc);
const waiting=(i=w)=> i===0 && states[0].answer===null && ['normal','long','offline'].includes(sc);
const answered=()=>w===0 && state().answer!==null;
const nameOf=(i,j=w)=> sc==='long'&&i===0?'Investigate delayed handshake recovery across the development and production workspace switcher':projects[j].tabs[i][0];
const kind=(i,j=w)=> j===0 && i===0 ? (waiting(j)?'wait':'work') : i===(j===0?3:1)||j===1&&i===2?'work':'check';
const col=k=>({wait:'amber',check:'green',work:'blue'})[k];
const say=t=>$('#announce').textContent=t;
function reset(){
 w=0;states=projects.map(()=>({tab:-1,answer:null,read:[],scroll:0,more:false}));sc=$('#scenario').value;
 pinned=true;drawer=false;hideSide=false;all=false;modal=null;render()
}
const btn=(a,label,cls='',attr='')=>'<button data-act="'+a+'" class="'+cls+'" '+attr+'>'+label+'</button>';
const icon=(a,art,title,cls='')=>btn(a,ic(art,18),'icon '+cls,'title="'+title+'" aria-label="'+title+'"');
const dot=(c='green')=>'<i class="dot '+c+'"></i>';
function sidebar(){
 let list='';
 if(sc==='normal'||sc==='long'||sc==='offline'){
 for(let k of ['wait','work','check']){
  let rows='';
  project().tabs.forEach((t,i)=>{
   if(kind(i)!==k)return;
   rows+=btn('term:'+i,ic(k,15,col(k))+'<span class="agenttext"><span class="crop">'+nameOf(i)+'</span><span class="agentmeta">'+t[1]+' · #'+(i+1)+' · '+project().name+'</span></span>','agent '+(!all&&state().tab===i?'sel':''),'title="'+nameOf(i)+' · Open terminal" '+(unavailable()?'disabled':''))
  });
  if(rows)list+='<div class="group">'+({wait:'Waiting for you',work:'Working',check:'Finished'})[k]+'</div>'+rows
 }
 }else list='<div class="group">'+({empty:'No active agents',denied:'Access unavailable',loading:'Loading…',error:'No recent report'})[sc]+'</div>';
 return (drawer?btn('drawer','','sheetclose','aria-label="Dismiss sidebar"'):'')+'<aside class="nav '+(drawer?'open':'')+'" '+(hideSide&&!drawer?'hidden':'')+'><div class="rail">'+icon('home','terminal','Workspaces',!all?'sel':'')+icon('overview','pulse','Overview',all?'sel':'')+icon('settings','gear','Settings')+'</div><div class="side"><div class="slabel">Workspaces</div><div class="host">'+ic('down',12)+ic('desktop',15)+'Local '+dot(sc==='offline'?'faded':'green')+'</div>'+
 projects.map((p,j)=>btn('ws:'+j,ic('folder',15)+p.name+(waiting(j)?'<span class="count">1</span>':''),'sidebutton '+(w===j&&!all?'sel':''))).join('')+
 '<div class="divider"></div><div class="slabel">Agents</div>'+list+'<div class="bottom">'+ic('desktop',15)+' &nbsp;All devices</div></div></aside>'
}
function strip(){
 const tab=(id,text,cls)=>btn('tab:'+id,text,'tab '+cls+(state().tab===id?' active':''),'role="tab" aria-selected="'+(state().tab===id)+'" tabindex="'+(state().tab===id?0:-1)+'" '+(id>=0?'title="'+nameOf(id)+'"':'title="Pinned workspace Briefing"'));
 return '<div class="tabstrip" role="tablist" aria-label="Workspace tabs">'+(pinned?tab(-1,ic('pin',16,'violet')+'Briefing'+(waiting()?'<span class="count">1</span>':''),'pin'):'')+
 (sc==='empty'||sc==='denied'||sc==='loading'||sc==='error'?'':project().tabs.map((t,i)=>tab(i,'<span class="num">'+(i+1)+'</span>'+dot(col(kind(i)))+'<span class="crop">'+nameOf(i)+'</span>','')).join(''))+'</div>'
}
function mast(title,desc,cap){return '<div class="hero">'+orbit()+'<div class="crumb">'+ic('folder',15)+cap+'</div><h3>'+title+'</h3><p>'+desc+'</p></div>'}
function group(title,count,body,more=''){return '<div class="section"><div class="sectionhead"><h4>'+title+' <span class="label">'+count+'</span></h4>'+more+'</div>'+body+'</div>'}
function item(i){
 const t=project().tabs[i], k=kind(i),read=state().read.includes(i), title=i===0&&answered()?project().reply[state().answer]:t[2];
 return btn('detail:'+i,ic(k,18,col(k))+'<div><div class="rowtitle"><span>'+title+'</span><span class="faded">'+(read?'Reviewed':i===0&&answered()?'Now':(w===0?['3m ago','14m ago','26m ago','4m ago']:['6m ago','4m ago','17m ago'])[i])+'</span></div><p>'+((i===0&&answered())?'The release agent received your reply.':t[3])+'</p></div>'+ic('right',15,'faded'),'row')
}
function eventsForWorkspace(){
 let events=w===0?[[0,'10:42','asked about the Linux build.'],[3,'10:41','started testing split panes.'],[1,'10:31','passed 18 reconnect tests.'],[2,'10:19','finished the shortcut fix.'],[1,'10:08','reproduced the wake failure.'],[0,'10:03','started the preview build.']]:[[1,'10:41','started a network check.'],[0,'10:39','verified all 24 messages.'],[2,'10:28','started a load test.'],[0,'10:24','restarted the test queue.'],[2,'10:13','prepared test messages.']];
 if(answered())events.unshift([0,'10:45','received your decision.']);
 return events
}
function timeline(){
 const events=eventsForWorkspace();
 let entries=events.slice(0,state().more?events.length:4).map(([i,time,text],index)=>btn('event:'+index,dot(time==='10:42'?'amber':col(kind(i)))+'<time>'+time+'</time><p><b>'+nameOf(i)+'</b> '+text+'</p>','event')).join('');
 return '<aside class="activity">'+group('Activity','',entries+btn('more',(state().more?'Show less':'Show all '+events.length+' events')+ic('down',14),'listlink'),'<span class="label">Today</span>')+'</aside>'
}
function briefing(){
 const p=project();
 if(sc!=='normal'&&sc!=='long'){
 let [title,body,act,cta]={
 empty:['You’re caught up','No new activity since your last visit. New agent reports will appear here.','normal','Load sample activity'],
 loading:['Checking for updates…','Waiting for the workspace to report.','normal','Finish loading'],
 offline:['Connection lost','Last contact at 10:42. Current status is unknown. Terminal actions are paused until the workspace reconnects.','normal','Reconnect'],
 error:['Briefing couldn’t load','The workspace did not return a complete report. Your review marks are safe.','normal','Try again'],
 denied:['Access required','You don’t have permission to read this workspace. Ask its owner for access.','normal','Restore sample access']}[sc];
 return '<div class="inside">'+mast('Briefing','Local · '+p.name,'Workspace')+'<div class="blank">'+ic(sc==='loading'?'work':sc==='empty'?'check':'pulse',28,'violet')+'<h4>'+title+'</h4><p class="intro">'+body+'</p><div class="action">'+btn(act,cta,'secondary')+'</div></div></div>'
 }
 let decision=waiting()?group('Needs you','1','<article class="question"><div class="source">'+ic('wait',16,'amber')+'<strong>'+nameOf(0)+'</strong><span>· Claude</span><span class="ago">3m ago</span></div><h4>'+p.question+'</h4><p>'+p.context+'</p><div class="action">'+btn('term:0',ic('terminal')+'Open terminal','primary')+btn('detail:0','View context '+ic('right',14),'textbtn')+'</div></article>'):'';
 let grouped=['check','work'].map(k=>{const rows=p.tabs.map((_,i)=>i).filter(i=>kind(i)===k);return group(k==='check'?'Completed':'In progress',rows.length,rows.map(item).join(''))}).join('');
 return '<div class="inside">'+mast('Since you left',answered()?'Decision sent. The reconnect fix passed its tests. No questions are waiting.':p.summary,p.name+' <span> / &nbsp; Last visit 47 min ago</span>')+'<div class="columns"><div>'+decision+grouped+'</div>'+timeline()+'</div></div>'
}
function terminal(){
 const i=state().tab,p=project(),t=p.tabs[i],first=i===0&&w===0;
 if(sc==='offline')return '<div class="terminal"><h4>Disconnected</h4>'+btn('normal','Reconnect','secondary')+'</div>';
 if(!t||unavailable()||sc==='empty')return '<div class="terminal"><h4>Terminal unavailable</h4>'+btn('settings','Open settings','secondary')+'</div>';
 return '<section class="terminal"><div class="terminalhead"><b>'+ic('terminal')+' &nbsp;'+nameOf(i)+' · '+t[1]+'</b>'+(pinned?btn('tab:-1',ic('back')+'Briefing','secondary'):'')+'</div><div class="green">~/'+p.name+' <span class="violet">⑂ '+t[4]+'</span></div><pre>$ '+t[1].toLowerCase()+'\n\n'+(first?'✓  macOS build passed\n…  Linux ARM tests running':t[3])+'</pre><h4>'+((first?p.question:t[2]))+'</h4>'+
 (first?(waiting()?'<p class="faded">Choose how to proceed with the preview.</p><div class="action">'+p.choices.map((c,j)=>btn('reply:'+j,c,j===0?'primary':'secondary')).join('')+'</div>':'<p class="violet">› '+p.choices[state().answer]+'</p><p class="green">✓ '+p.reply[state().answer]+'.</p>'):'<p class="faded">› _</p>')+'<div class="termfoot faded">Simulated terminal · Sample data only. No commands or replies leave this page.</div></section>'
}
function overview(){
 return '<div class="inside">'+mast('Overview','Select an agent to open its terminal directly.','All workspaces')+(unavailable()||sc==='empty'?'<div class="blank">No live agents to show.</div>':projects.map((p,j)=>group(p.name,p.tabs.length,p.tabs.map((t,i)=>btn('agent:'+j+':'+i,ic(kind(i,j),17,col(kind(i,j)))+'<div><b>'+nameOf(i,j)+'</b><p>'+t[1]+' · '+({wait:'Waiting for you',work:'Working',check:'Finished'})[kind(i,j)]+'</p></div>'+ic('right'),'row')).join(''))).join(''))+'</div>'
}
function popup(){
 const evt=origin?.startsWith('event:')?eventsForWorkspace()[Number(origin.split(':')[1])]:null;
 const prefs=modal==='settings',p=project(),t=p.tabs[modal],first=modal===0&&w===0;
 return '<div class="shade"><section class="pop" role="dialog" aria-modal="true" aria-labelledby="mt"><div class="prefshead"><h4 id="mt">'+(prefs?'Workspace settings':'Report details')+'</h4>'+icon('close','close','Close dialog')+'</div>'+
 (prefs?'<label><input id="pin" type="checkbox" '+(pinned?'checked':'')+'> Show Briefing as the first tab</label><p>Applies to every workspace in this preview. Hiding the tab keeps your terminals and review marks intact.</p>':
 '<div class="source">'+ic(kind(modal),17,col(kind(modal)))+p.name+' · '+t[1]+' · Terminal '+(modal+1)+'</div><p><strong>'+nameOf(modal)+'</strong></p>'+(evt?'<p class="violet">'+evt[1]+' · '+nameOf(modal)+' '+evt[2]+'</p>':'')+'<p>'+(first?(waiting()?p.question:p.reply[state().answer]):t[2])+'</p><p>'+t[3]+'</p><p class="label">Source · '+t[4]+'</p><div class="action">'+btn('term:'+modal,ic('terminal')+'Open terminal','primary')+(kind(modal)==='check'?btn('mark:'+modal,state().read.includes(modal)?'Undo review':'Mark reviewed','secondary'):'')+'</div>')+'</section></div>'
}
function render(focus){
 const p=project(),s=state(),tab=s.tab;
 const title=all?'Overview':p.name;
 const status=({offline:'Disconnected',empty:'No new activity',denied:'No access',loading:'Loading…',error:'Report unavailable'})[sc]||'Connected';
 $('#app').innerHTML='<div class="bar"><div class="left"><div class="lights" aria-hidden="true"><i></i><i></i><i></i></div>'+icon('drawer','panel','Toggle sidebar')+'</div><div class="crumb">'+ic(all?'pulse':'folder',15)+title+' <span>· Local</span></div><div class="left">'+icon('overview','pulse','All workspaces','compact')+icon('settings','gear','Workspace settings')+'</div></div><div class="shell">'+sidebar()+'<div class="content">'+(all?'':strip())+'<div class="view" tabindex="0" aria-label="'+title+'">'+(all?overview():tab===-1?briefing():terminal())+'</div></div></div><div class="foot"><span class="left">'+ic('branch',13)+' '+(tab>=0&&!all&&!unavailable()&&sc!=='empty'?p.tabs[tab][4]:'main')+'</span><span class="left">'+dot(unavailable()?'amber':'green')+status+'</span></div>'+(modal!==null?popup():'');
 if(!all&&tab===-1)$('.view').scrollTop=s.scroll;
 const selected=$('.tab.active');
 if(selected&&tab>=0){const bar=$('.tabstrip');bar.scrollLeft=Math.max(0,selected.offsetLeft+selected.offsetWidth-bar.clientWidth)}
 if(modal!==null){$('.bar').inert=true;$('.shell').inert=true;$('.pop button').focus({preventScroll:true})}
 if(drawer){$('.content').inert=true;$('.nav button').focus({preventScroll:true})}
 if(focus)$(focus)?.focus({preventScroll:true});
 const small=zoomWidth<640;
 $('#guideTitle').textContent=compare?'Compare the two views':all?'Overview spans both workspaces':tab>=0?'Inside a sample terminal':sc==='normal'&&waiting()?'Try the handoff':'Explore the workspace';
 $('#guideText').textContent=(compare?'The original 1200 × 780 capture scales to fit. The proposed tab responds to the chosen width.':all?'Choose an agent to go straight to its terminal. Use Workspaces to return.':tab>=0&&tab===0&&waiting()?'Pick a sample response, then go back to Briefing. The decision will move into activity.':answered()?'Switch to relay, then back to spaceport. Each workspace remembers its last tab.':w===1?'Open a report to see its source. Switch back to spaceport to find your previous tab.':sc!=='normal'?'Use the scenario menu to try another case. Reset restores the original example.':'Open the preview terminal, choose a sample reply, then return to Briefing. Try the other workspace or hide the tab in Settings.')+(small?' Below 640 px is a layout study. The desktop app stops at 640 px.':'')
}
function resize(){
 const avail=$('#after').clientWidth,wide=zoomWidth,height=wide<600?825:wide<980?855:800;
 const scale=Math.min(1,avail/wide);
 $('#px').textContent=wide+' px';$('#range').value=wide;
 Object.assign($('#frame').style,{width:(wide*scale)+'px',height:(height*scale)+'px'});
 Object.assign($('#native').style,{width:wide+'px',height:height+'px',transform:'scale('+scale+')'});
 $('.still').style.maxWidth=wide+'px';
 if(drawer&&wide>800){drawer=false;render()}
}
function remember(){if(!all&&state().tab===-1&&$('.view'))state().scroll=$('.view').scrollTop}
function setWidth(v){remember();zoomWidth=Number(v);resize();render()}
function gotoTab(i){state().tab=i;drawer=false;all=false;modal=null;render('.tab.active');say(i===-1?'Briefing':nameOf(i))}
function mode(value){
 compare=value==='compare';$('#before').hidden=!compare;$('#after h2').hidden=!compare;$('#stage').classList.toggle('compare',compare);
 $$('[data-view]').forEach(b=>b.setAttribute('aria-pressed',String(b.dataset.view===value)));remember();resize();render()
}
let origin;
$('#app').onclick=e=>{
 const b=e.target.closest('[data-act]');if(!b)return;
 const [a,n,j]=b.dataset.act.split(':'),i=Number(n);remember();
 if(a==='term'||a==='tab'){gotoTab(i);return}
 if(a==='agent'){w=i;gotoTab(Number(j));return}
 if(a==='ws'||a==='home'){if(a==='ws')w=i;all=drawer=false;render('.tab.active');return}
 if(a==='drawer'){if(zoomWidth<=800)drawer=!drawer;else hideSide=!hideSide}
 if(a==='overview'){all=b.closest('.rail')?true:!all;drawer=false}
 if(a==='event'){modal=eventsForWorkspace()[i][0];origin=b.dataset.act;drawer=false}
 if(a==='detail'||a==='settings'){modal=a==='detail'?i:'settings';origin=b.dataset.act;drawer=false}
 if(a==='mark'){let r=state().read;state().read=r.includes(i)?r.filter(x=>x!==i):[...r,i];modal=null;say('Review mark updated')}
 if(a==='close')modal=null;
 if(a==='more')state().more=!state().more;
 if(a==='reply'){state().answer=i;state().scroll=0;say('Sample decision recorded')}
 if(a==='normal'){$('#scenario').value='normal';reset();return}
 render(a==='close'||a==='mark'?'[data-act="'+origin+'"]':a==='more'?'[data-act=more]':a==='reply'?'.terminalhead button':undefined)
};
$('#app').onchange=e=>{
 if(e.target.id!=='pin')return;
 pinned=e.target.checked;
 if(!pinned)for(const s of states)if(s.tab===-1)s.tab=0;
 if(pinned&&(unavailable()||sc==='empty'))for(const s of states)s.tab=-1;
 render('#pin')
};
$('#app').onkeydown=e=>{
 if(e.key==='Escape'&&(modal!==null||drawer)){e.preventDefault();modal=null;drawer=false;render('[data-act="drawer"]');return}
 if(modal!==null||drawer||all)return;
 if((e.metaKey||e.ctrlKey)&&/^[1-9]$/.test(e.key)&&Number(e.key)<=project().tabs.length&&!unavailable()&&sc!=='empty'){e.preventDefault();remember();gotoTab(Number(e.key)-1);return}
 const tabs=$$('.tab'),idx=tabs.indexOf(e.target);
 if(idx<0)return;
 const next={ArrowRight:(idx+1)%tabs.length,ArrowLeft:(idx+tabs.length-1)%tabs.length,Home:0,End:tabs.length-1}[e.key];
 if(next!==undefined){e.preventDefault();tabs[next].click()}
};
$('#notes').onclick=()=>{const open=$('#details').hidden;$('#details').hidden=!open;$('#notes').setAttribute('aria-expanded',String(open));$('#notes span').textContent=open?'−':'+'};
$('#scenario').onchange=reset;
$('#reset').onclick=()=>{$('#scenario').value='normal';reset();resize()};
$$('[data-view]').forEach(b=>b.onclick=()=>mode(b.dataset.view));
$$('[data-size]').forEach(b=>b.onclick=()=>setWidth(b.dataset.size));
$('#range').oninput=e=>setWidth(e.target.value);
$('#enlarge').onclick=()=>$('#lightbox').showModal();
zoomWidth=innerWidth<650?390:1280;
reset();resize();new ResizeObserver(resize).observe($('#after'));
