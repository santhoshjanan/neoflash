// T5 walkthrough: Goals. Used by the studio and, without a book, by the Bookshelf. Held in this tab only.
// The counting here is illustrative. The real rules need Rust tests.
const Goals=(()=>{
 const inBook=!!$('desk'),set={daily:0,book:0,endsAt:0},G={clock:()=>new Date()};
 // Each day holds what was written (w words, c characters) and the story total then (tw, tc).
 // Days written before the count changed have only one unit.
 let days={},sprint=null,seen={w:0,c:0},key='',lastCut=null,cutKey=null,pasted=null,hold=false;
 let fails=0,unsaved=false,target=500,serial=0,say='',day=29;
 const fmt=n=>n.toLocaleString('en-US'),unit=()=>byChars()?'c':'w',unitWord=(u,n)=>(u==='c'?'character':'word')+(n===1?'':'s');
 const iso=d=>d.getFullYear()+'-'+String(d.getMonth()+1).padStart(2,'0')+'-'+String(d.getDate()).padStart(2,'0');
 function writingDay(d=G.clock()){d=new Date(d);if(d.getHours()<set.endsAt)d.setDate(d.getDate()-1);return iso(d)}

 // Today's tally. A new day starts from the total before the first edit, and ends the undo step in progress.
 function today(){
  const k=writingDay();if(k!==key){key=k;if(inBook)typing=null}
  return days[k]??={w:0,c:0,tw:seen.w,tc:seen.c}
 }
 const bump=(t,d)=>{t.w=Math.max(0,t.w+d.w);t.c=Math.max(0,t.c+d.c)};
 const change=()=>{const now=storyTotal(),d={w:now.w-seen.w,c:now.c-seen.c};seen=now;return d};
 const keyOf=t=>t.replace(/[^\p{L}\p{M}\p{N}]+/gu,' ').trim().toLowerCase();
 // Counts a change the writer made. Returns what it took away, so the same words can come back later.
 function apply(d){
  const t=today(),had={...t},ran=sprint&&{...sprint};bump(t,d);if(sprint)bump(sprint,d);
  const lost={day:key,w:Math.max(0,had.w-t.w),c:Math.max(0,had.c-t.c),sprint:sprint?.id,sw:ran?Math.max(0,ran.w-sprint.w):0,sc:ran?Math.max(0,ran.c-sprint.c):0};
  if(sprint&&sprint[unit()]>=sprint.target){toast('Sprint finished: '+sprintSum()+'.');sprint=null}
  return lost
 }
 // Words that only come back are not new. They return what they took, on the same day.
 function giveBack(r){
  const t=today();if(!r)return;if(r.day===key)bump(t,r);if(sprint&&r.sprint===sprint.id)bump(sprint,{w:r.sw,c:r.sc})
 }
 function wrote(){
  if(hold)return;today();const d=change(),p=pasted,cut=cutKey;pasted=cutKey=null;if(!d.w&&!d.c)return;
  if(p&&d.c>0&&lastCut&&p.key&&p.key===lastCut.key){giveBack(lastCut);lastCut=null}
  else if(!p?.large){const lost=apply(d);if(cut)lastCut={...lost,key:cut}}
 }
 const incoming=text=>({key:keyOf(text),large:measure(text)>=(byChars()?400:100)});
 function paste(text,insert){today();hold=true;try{insert()}finally{hold=false}pasted=incoming(text);wrote();sync()}
 function before(e){
  today();
  if(['deleteByCut','deleteByDrag'].includes(e.inputType)&&tab==='manuscript')cutKey=keyOf(getSelection().toString());
  if(e.inputType==='insertFromDrop')pasted=incoming(e.dataTransfer?.getData('text/plain')||'')
 }
 const take=()=>{today();return apply(change())};
 const putBack=r=>{today();change();giveBack(r)};
 const capture=()=>({day:writingDay(),w:today().w,c:today().c,sprint:sprint&&{id:sprint.id,w:sprint.w,c:sprint.c},cut:lastCut});
 function undo(s){
  const t=today(),d=change(),down={w:Math.min(0,d.w),c:Math.min(0,d.c)};
  if(s.day===key){t.w=s.w;t.c=s.c}else bump(t,down);
  if(sprint)s.sprint?.id===sprint.id?Object.assign(sprint,s.sprint):bump(sprint,down);
  lastCut=s.cut
 }
 // Everything else, such as opening, moving or restoring, changes the total only.
 function sync(){if(hold)return;const t=today();seen=storyTotal();t.tw=seen.w;t.tc=seen.c;paint()}

 // Sprint
 const minutes=()=>Math.max(0,Math.round((G.clock()-sprint.started)/6e4));
 const sprintSum=()=>amount(sprint[unit()])+' in '+(minutes()?minutes()+' min':'less than a minute');
 function startSprint(n){target=n;typing=null;sprint={id:++serial,target:n,w:0,c:0,started:G.clock()};paint()}
 function endSprint(){const text='Sprint ended: '+sprintSum()+'.';sprint=null;paint();return text}
 function leave(){
  if(sprint)sessionStorage.setItem('neoflash-left',endSprint().replace('Sprint','Your sprint in '+$('bookTitle').textContent));
 }
 function paint(){
  if(!inBook)return;const n=today()[unit()],b=$('today'),met=!sprint&&set.daily>0&&n>=set.daily;
  b.textContent=sprint?fmt(sprint[unit()])+' / '+fmt(sprint.target)+' sprint':fmt(n)+(set.daily?' / '+fmt(set.daily):'')+' today';
  b.classList.toggle('chrome',!sprint);b.classList.toggle('met',met);
  b.title=(met?'Daily goal reached. ':'')+'Open Goals';b.setAttribute('aria-label',b.textContent+'. '+b.title)
 }

 // Window
 const d=el('dialog','');d.id='goals';d.setAttribute('aria-labelledby','goalTitle');document.body.append(d);
 function save(){unsaved=fails>0;if(unsaved)fails--;showFailure();return !unsaved}
 function showFailure(){const f=$('goalFailed');if(f)f.hidden=!unsaved;if(inBook)paintUnsaved()}
 const make=(label,cls,fn)=>{const b=el('button',cls,label);b.type='button';b.onclick=fn;return b};
 const parse=v=>{v=v.replace(/[,\s]/g,'');return v===''?0:/^\d{1,8}$/.test(v)?+v:null};
 const HOURS=Array.from({length:24},(_,h)=>h===0?'Midnight':h===12?'Noon':(h%12)+(h<12?' am':' pm'));
 function row(id,label,control,after){
  const r=el('div','goalRow'),l=el('label','',label),error=el('p','goalError','');
  control.id=id;l.htmlFor=id;error.id=id+'Error';error.setAttribute('role','alert');control.setAttribute('aria-describedby',error.id);
  const side=el('span','side');side.append(control);if(after)side.append(after);r.append(l,side,error);return r
 }
 function problem(input,text){
  $(input.id+'Error').textContent=text;text?input.setAttribute('aria-invalid','true'):input.removeAttribute('aria-invalid')
 }
 const input=(value,hint)=>{const i=el('input','');i.type='text';i.inputMode='numeric';i.autocomplete='off';i.value=value?fmt(value):'';i.placeholder=hint;return i};
 function goalRow(name,label,hint){
  const i=input(set[name],hint);i.dataset.goal=label;
  i.oninput=()=>{
   const n=parse(i.value);problem(i,n===null?'Enter a whole number, or leave it blank.':'');
   if(n!==null&&n!==set[name]){set[name]=n;save();refresh();paint()}
  };
  return row('goal-'+name,label,i)
 }
 function sprintRow(){
  if(sprint){
   const r=el('div','goalRow'),s=el('span','side');s.append(el('span','',fmt(sprint[unit()])+' / '+fmt(sprint.target)+' '+unitWord(unit(),2)+' · '+minutes()+' min'),make('End sprint','boxed',()=>{say=endSprint();d.close()}));
   r.append(el('span','','Sprint'),s);return r
  }
  const i=input(target,'500'),go=make('Start sprint','boxed',()=>{
   const n=parse(i.value);if(!n||n<50){problem(i,'Choose a target of at least 50.');i.focus();return}
   startSprint(n);say='Sprint started: '+amount(n)+'.';d.close()
  }),after=el('span','side');
  i.oninput=()=>problem(i,'');i.onkeydown=e=>{if(e.key==='Enter'&&!e.isComposing){e.preventDefault();go.click()}};
  after.append(el('span','',unitWord(unit(),2)),go);return row('goal-sprint','Sprint',i,after)
 }
 function open(){
  if(d.open)return;say='';day=29;d.className=inBook?'':'small';
  const title=el('h2','',inBook?$('bookTitle').textContent+' — progress':'Goals');title.id='goalTitle';
  const panel=el('div',''),foot=el('div',''),failed=el('span','');panel.id='goalPanel';foot.id='goalFoot';failed.id='goalFailed';failed.hidden=!unsaved;failed.setAttribute('role','alert');
  failed.append('! Not saved ',make('Retry','',()=>{if(save())$('goalDone').focus()}));
  if(inBook)panel.append(progress());
  const pick=el('select','');HOURS.forEach((t,h)=>{const o=el('option','',t);o.value=h;pick.append(o)});pick.value=set.endsAt;
  pick.onchange=()=>{set.endsAt=+pick.value;today();save();if(inBook)sync();refresh()};
  const chars=inBook&&byChars();
  panel.append(goalRow('daily','Daily goal',chars?'2,000':'500'));
  if(inBook)panel.append(goalRow('book','Book goal',chars?'100,000':'80,000'));
  panel.append(row('goal-ends','Day ends at',pick));if(inBook)panel.append(sprintRow());
  const done=make('Done','primary',()=>d.close());done.id='goalDone';foot.append(failed,done);
  d.replaceChildren(title,panel,foot);refresh();if(inBook)closeList();
  d.showModal();showFailure();panel.scrollTop=0;done.focus()
 }
 // An entry that was never valid is dropped, and the writer is told what stayed.
 d.onclose=()=>{
  const bad=[...d.querySelectorAll('[data-goal][aria-invalid]')].map(i=>{const v=set[i.id.slice(5)];return i.dataset.goal+(v?' stays '+fmt(v):' is still off')+'.'});
  if(inBook){paintUnsaved();backToPage()}
  const text=[say,...bad].filter(Boolean).join(' ');if(text)toast(text)
 };
 let outside=false;d.onpointerdown=e=>outside=e.target===d;d.onclick=e=>{if(outside&&e.target===d)d.close()};
 d.oncancel=e=>{if(inBook&&composing)e.preventDefault()};
 d.onkeydown=e=>wrapTab(e,d);
 function wrapTab(e,box){
  if(e.isComposing||e.key!=='Tab')return;
  const stops=[...box.querySelectorAll('button,input,select,summary,[tabindex="0"]')].filter(n=>n.getClientRects().length),a=document.activeElement;
  if(a===(e.shiftKey?stops[0]:stops.at(-1))||e.shiftKey&&!stops.includes(a)){e.preventDefault();(e.shiftKey?stops.at(-1):stops[0]).focus()}
 }

 // Progress: three figures, two charts over the same 30 days, and a table.
 function history(){
  const u=unit(),o=u==='w'?'c':'w',[y,m,a]=today()&&key.split('-').map(Number),list=[];
  for(let i=29;i>=0;i--){const date=new Date(y,m-1,a-i,12);list.push({date,e:days[iso(date)]})}
  const has=(r,x)=>r.e&&Number.isFinite(r.e[x])&&Number.isFinite(r.e['t'+x]);
  const old=list.findLastIndex(r=>r.e&&!has(r,u)); // the last day counted in the other unit
  for(const [from,to,x] of [[0,old+1,o],[old+1,30,u]]){
   const part=list.slice(from,to),first=part.find(r=>has(r,x));let total=first?Math.max(0,first.e['t'+x]-first.e[x]):0;
   for(const r of part){r.n=has(r,x)?Math.max(0,r.e[x]):0;if(has(r,x))total=r.e['t'+x];r.total=total;r.unit=x}
  }
  list.old=old;return list
 }
 const dayName=(r,i)=>i===29?'Today':r.date.toLocaleDateString('en-US',{month:'short',day:'numeric'});
 function progress(){
  const box=el('div',''),stats=el('div',''),chart=el('div',''),read=el('p',''),note=el('p',''),more=el('details',''),table=el('table','');
  stats.id='goalStats';chart.id='goalChart';read.id='goalRead';note.id='goalNote';table.id='goalTable';
  chart.tabIndex=0;chart.setAttribute('role','slider');chart.setAttribute('aria-label','Writing over the last 30 days');chart.setAttribute('aria-valuemin','1');chart.setAttribute('aria-valuemax','30');
  chart.onkeydown=e=>{
   const to={ArrowLeft:day-1,ArrowDown:day-1,ArrowRight:day+1,ArrowUp:day+1,Home:0,End:29}[e.key];
   if(to!==undefined){e.preventDefault();day=Math.min(29,Math.max(0,to));draw()}
  };
  chart.onpointermove=e=>{const b=chart.getBoundingClientRect(),at=Math.floor(((e.clientX-b.left)/b.width*W-LEFT)/STEP);day=Math.min(29,Math.max(0,at));draw()};
  chart.onpointerleave=()=>{day=29;draw()};
  more.append(el('summary','','Show as a table'),table);box.append(stats,chart,read,note,more);return box
 }
 function refresh(){
  if(!inBook||!$('goalStats'))return;const u=unit(),n=today()[u],total=seen[u];
  $('goalStats').replaceChildren(...[[fmt(total),'total '+unitWord(u,2)],[fmt(n),'today'],[set.book?Math.min(100,Math.round(total/set.book*100))+'%':'—','of book goal']].map(([v,l])=>{const s=el('div','');s.append(el('strong','',v),el('span','',l));return s}));
  const list=history(),head=el('tr',''),t=$('goalTable');
  for(const h of ['Day','Written','Total']){const c=el('th','',h);c.scope='col';head.append(c)}
  const goals=[set.daily&&'Daily goal '+fmt(set.daily),set.book&&'Book goal '+fmt(set.book)].filter(Boolean).join(' · ');
  t.replaceChildren(...(goals?[el('caption','',goals)]:[]),head,...list.map((r,i)=>{const w=el('tr',''),x=el('th','',dayName(r,i));x.scope='row';w.append(x,el('td','',fmt(r.n)+' '+unitWord(r.unit,r.n)),el('td','',fmt(r.total)));return w}).reverse());
  $('goalNote').textContent=list.old<0?'':'Days up to '+dayName(list[list.old],list.old)+' were counted in '+unitWord(list[0].unit,2)+'. The chart leaves them out. The table has them.';
  draw()
 }
 const W=560,LEFT=46,STEP=(W-LEFT-4)/30,NS='http://www.w3.org/2000/svg';
 const nice=m=>{m=Math.max(10,m);const p=10**Math.floor(Math.log10(m));return [1,2,2.5,5,10].map(x=>x*p).find(x=>x>=m)};
 const short=n=>n<1e4?fmt(n):n<1e6?+(n/1e3).toFixed(1)+'K':+(n/1e6).toFixed(1)+'M';
 function draw(){
  const list=history(),u=unit(),svg=document.createElementNS(NS,'svg'),mid=i=>LEFT+STEP*(i+.5);
  const add=(tag,cls,at,text)=>{const n=document.createElementNS(NS,tag);n.setAttribute('class',cls);for(const k in at)n.setAttribute(k,at[k]);if(text!==undefined)n.textContent=text;svg.append(n)};
  svg.setAttribute('viewBox','0 0 '+W+' 214');svg.setAttribute('aria-hidden','true');
  const shown=list.filter((r,i)=>i>list.old);
  const plot=(title,top,bottom,max,goal,body)=>{
   const y=v=>bottom-(bottom-top)*v/max;
   add('text','plotTitle',{x:LEFT,y:top-9},title);
   for(const v of [0,max]){add('line','grid',{x1:LEFT,x2:W-4,y1:y(v),y2:y(v)});add('text','tick',{x:LEFT-7,y:y(v)+4,'text-anchor':'end'},short(v))}
   body(y);
   if(goal){add('line','goalLine',{x1:LEFT,x2:W-4,y1:y(goal),y2:y(goal)});add('text','goalLabel',{x:W-4,y:y(goal)-5,'text-anchor':'end'},'Goal '+fmt(goal))}
  };
  add('line','cross',{x1:mid(day),x2:mid(day),y1:24,y2:194});
  plot('Each day',26,96,nice(Math.max(set.daily,...shown.map(r=>r.n))),set.daily,y=>list.forEach((r,i)=>{
   if(i<=list.old||!r.n)return;const x=mid(i)-5.5,h=Math.max(2,96-y(r.n)),k=Math.min(4,h);
   add('path','bar'+(i===day?' on':''),{d:`M${x},96v${-(h-k)}q0,${-k} ${k},${-k}h${11-2*k}q${k},0 ${k},${k}v${h-k}z`})
  }));
  plot('Total',130,194,nice(Math.max(set.book,...shown.map(r=>r.total))),set.book,y=>{
   const pts=list.map((r,i)=>mid(i)+','+y(r.total)).slice(list.old+1);
   if(pts.length>1)add('polyline','totalLine',{points:pts.join(' ')});
   if(day>list.old)add('circle','dot',{cx:mid(day),cy:y(list[day].total),r:4})
  });
  add('text','tick',{x:LEFT,y:210},dayName(list[0],0));add('text','tick',{x:W-4,y:210,'text-anchor':'end'},'Today');
  const r=list[day],name=r.date.toLocaleDateString('en-US',{weekday:'short',month:'short',day:'numeric'})+(day===29?', today':''),wrote=fmt(r.n)+' '+unitWord(r.unit,r.n);
  const chart=$('goalChart');chart.replaceChildren(svg);chart.setAttribute('aria-valuenow',day+1);chart.setAttribute('aria-valuetext',name+': '+wrote+', '+fmt(r.total)+' total');
  $('goalRead').replaceChildren(el('strong','',wrote),' · '+fmt(r.total)+' total · '+name)
 }

 // Fixtures. Past days are made up, and end at the total before today.
 function past(list,wroteToday,u='w'){
  let total=storyTotal()[u]-wroteToday;const k=writingDay(),[y,m,a]=k.split('-').map(Number);
  list.slice().reverse().forEach((n,i)=>{if(n)days[iso(new Date(y,m-1,a-1-i,12))]={[u]:n,['t'+u]:total};total-=n})
 }
 const setToday=(w,c)=>{seen=storyTotal();Object.assign(today(),{w,c,tw:seen.w,tc:seen.c})};
 const MONTH=[0,120,260,0,310,90,0,0,275,180,40,330,0,150,260,0,0,95,210,300,0,60,255,140,0,190,280,75,220];
 function fixture(h){
  set.daily=500;
  if(h==='#goals-39'||h==='#goals-over'){
   for(const c of book.filter(isStory)){c.text='';c.sections=[]}
   find('e4').text='The last ferry left at six. By half past, the only sound on the water was the soft knock of a loose oar against the landing.\nMeera turned the envelope over. Her father had written just one short line.';
   set.daily=0;if(h==='#goals-over')set.book=30;const t=storyTotal();setToday(t.w,t.c);return
  }
  if(h==='#goals-empty'||h==='#options-fresh'){
   set.daily=0;if(h==='#goals-empty'){book=[entry('chapter')];selected=book[0].id;notes={};darlings=[];snaps=[]}
   return setToday(0,0)
  }
  if(['#goals','#goals-characters','#goals-error'].includes(h)){
   const lines=['The road below the house had gone under in the night, and nobody in the village spoke of it.','She counted the boats twice and found one missing.','Her father used to say that a river only borrows.','The boatman mended his rope without looking up.','In the kitchen the lamp was already lit, though she had told no one she was coming.'];
   find('e9').text=Array.from({length:84},(_,i)=>lines.map((l,j)=>lines[(i+j*2)%5]).slice(0,3+i%3).join(' ')).join('\n');
   if(h==='#goals-characters'){opts.countUnit='chars';set.daily=1000;set.book=20000;past(MONTH.map(n=>n*4),760,'c');return setToday(180,760)}
   set.daily=250;set.book=5000;past(MONTH,180);if(h==='#goals-error')fails=2;return setToday(180,760)
  }
  past([14,0,22,9,0,17],0);setToday(0,0);
  if(h==='#goals-sprint'||h==='#options-notes'){startSprint(500);Object.assign(sprint,{w:12,c:51,started:new Date(G.clock()-4*6e4)});setToday(12,51)}
 }

 if(!inBook){
  // The Bookshelf has no menus in this walkthrough. In the app, File → Goals… opens this too.
  addEventListener('keydown',e=>{if((e.ctrlKey||e.metaKey)&&e.key===','&&view==='shelf'&&!document.querySelector('dialog[open]')){e.preventDefault();open()}});
  addEventListener('load',()=>setTimeout(()=>{
   if(location.hash==='#goals-library')open();
   const left=sessionStorage.getItem('neoflash-left');sessionStorage.removeItem('neoflash-left');if(left&&view==='shelf')toast(left)
  }))
 }
 function toast(text){
  if(inBook)return window.toast(text);
  let n=$('shelfToast');if(!n){n=el('div','');n.id='shelfToast';n.setAttribute('role','status');document.body.append(n)}
  n.textContent=text;setTimeout(()=>n.textContent='',6000)
 }
 if(inBook){$('today').onclick=open;setInterval(paint,3e4)}
 // Descriptors keep the getters live; Object.assign would copy today's values once.
 // One book's goals and days, kept between visits in the T6 session.
 const state=()=>({days,set:{...set}});
 function load(s){days=s?.days||{};sprint=lastCut=null;key='';Object.assign(set,s?.set||{daily:0,book:0,endsAt:0});seen=storyTotal()}
 return Object.defineProperties(G,Object.getOwnPropertyDescriptors({set,state,load,open,save,wrote,paste,before,take,putBack,capture,undo,sync,paint,leave,fixture,wrapTab,writingDay,startSprint,
  endForCount(){if(sprint)sprint=null;lastCut=null;typing=null},
  get days(){return days},get key(){return key},get today(){return today()},get sprint(){return sprint},get unsaved(){return unsaved},
  get hasPast(){today();return Object.entries(days).some(([k,e])=>k!==key&&(e.w||e.c))}}))
})();
