// T4 walkthrough: Options. Settings are held in this tab only.
const FEATURES=[
 ['cards','Outline cards','The outline as index cards, loose cards, and cards beside the page.'],
 ['notesPages','Chapter notes pages','A notes page for each chapter, beside the book’s own.'],
 ['poetry','Poetry paragraphs','Lines set in from the margins, in italic.'],
 ['footnotes','Footnotes','Numbered notes at the foot of the page.'],
 ['formatting','Alignment and other fonts','Center, right-align or justify, and use any font on your computer.'],
 ['penNames','Pen names and bound shelves','Shelves under other names, and a shelf bound into one book.'],
 ['covers','Painted covers','Covers painted with your own OpenAI key. Turning this on sends nothing.'],
 ['pages','Page views','See the book as printed pages, and choose the page width.'],
 ['focus','Focus mode','Dim everything but the paragraph you’re writing.'],
 ['readAloud','Read aloud and Look Up','Hear your words in your computer’s voice, and look up a word.'],
 ['vim','Vim keys','Move around the page with h j k l and friends, the vim way. Turned on only by itself.'],
 ['exports','More exports','Manuscript Format, plain text, Markdown and web page, and Import Chapters.']
];
// Turn all on skips Vim, because it changes how typing works.
const EASY=FEATURES.map(f=>f[0]).filter(k=>k!=='vim');
let opts={features:{notesPages:true},markdown:true,nbspMarks:false,pressHold:true,writingStyle:'pantser',countUnit:'words',chapterTitles:false,uiLanguage:'en',spellLanguage:'en-US',uiZoom:1};
let dictionaries=[],languages=[['en','English']],onMac=false,optFails=0,optUnsaved=false,composing=false;
const UI_MIN=0.9,UI_MAX=3;
const featureOn=k=>!!opts.features[k];
const byChars=()=>opts.countUnit==='chars';
// Characters leave out spaces, combining marks and invisible characters, so മലയാളം is four.
const measureAs=(t,chars)=>chars?(t.match(/[^\s\p{M}\p{Cf}]/gu)||[]).length:t.split(/\s+/).filter(Boolean).length,measure=t=>measureAs(t,byChars());
const amount=n=>n.toLocaleString('en-US')+' '+(byChars()?'character':'word')+(n===1?'':'s');

function optionsFixture(h){
 if(h==='#options-fresh'){opts.features={};notes={};darlings=[];snaps=[]}
 if(h==='#options-legacy')opts.features=Object.fromEntries(EASY.map(k=>[k,true]));
 if(h==='#options-notes')opts.features={notesPages:true}
 if(h==='#options-error')optFails=2;
 if(h==='#options-mac'){onMac=true;languages=[['en','English'],['de','Deutsch']]}
}
function saveOptions(note=''){
 optUnsaved=optFails>0;if(optUnsaved)optFails--;
 $('optNote').textContent=optUnsaved?'':note;paintUnsaved();return !optUnsaved
}
const unsavedNames=()=>[optUnsaved&&'Options',Goals.unsaved&&'Goals'].filter(Boolean).join(' and ');
function paintUnsaved(){
 $('optFailed').hidden=!optUnsaved;$('optState').hidden=!unsavedNames()||$('options').open||$('goals').open;
 $('optState').firstChild.textContent='! '+unsavedNames()+' not saved'
}
function retryOptions(){
 if($('options').open){if(saveOptions('Saved.'))$('optDone').focus();return}
 const was=unsavedNames();if(optUnsaved)saveOptions();if(Goals.unsaved)Goals.save();
 const left=unsavedNames();toast(left?left+' are still not saved. They stay in effect in this window.':was+' saved.');if(!left)backToPage()
}
function applyOptions(){
 document.documentElement.style.setProperty('--ui',opts.uiZoom);
 if(!featureOn('focus'))root.classList.remove('focusMode');
 // A page with notes stays. An empty one steps back to the book's own.
 if(!featureOn('notesPages')&&notePage!=='book'&&!hasNotes(notePage)){if(tab==='notes')lastPoint=null;notePage='book'}
 render()
}
function setOption(key,value,note){opts[key]=value;applyOptions();paintOptions();return saveOptions(note)}

function paintOptions(){
 const panel=$('optPanel'),at=panel.scrollTop,focused=document.activeElement?.dataset?.opt;
 const box=(key,on,label,desc,fn)=>{
  const l=el('label','opt'),i=el('input'),t=el('span');i.type='checkbox';i.checked=on;i.dataset.opt=key;i.onchange=()=>fn(i.checked);
  t.append(el('b','',label));if(desc){const d=el('small','',desc);d.id='opt-'+key;i.setAttribute('aria-describedby',d.id);t.append(d)}
  i.setAttribute('aria-label',label);l.append(i,t);return l
 };
 const pick=(key,label,list,fn)=>{
  const l=el('label','opt pick'),s=el('select');s.dataset.opt=key;for(const [v,t] of list){const o=el('option','',t);o.value=v;s.append(o)}
  s.value=opts[key];s.onchange=()=>fn(s.value);l.append(el('b','',label),s);return l
 };
 const act=(key,label,fn,aria)=>{const b=button(label,'',fn);b.dataset.opt=key;if(aria)b.setAttribute('aria-label',aria);return b};
 const group=(label,...items)=>{const d=el('div','opt pick'),s=el('span','steps');s.append(...items);d.append(el('b','',label),s);d.setAttribute('role','group');d.setAttribute('aria-label',label);return d};
 const all=EASY.every(featureOn),head=el('div','optHead');
 head.append(el('h3','','Features'),act('all',all?'Turn all off':'Turn all on',()=>{
  const next={...opts.features};for(const k of EASY)next[k]=!all;if(all)next.vim=false;setOption('features',next,all?'All features are off.':'All features are on, except Vim keys.')
 }));
 const rows=[head,el('p','lead','Turn on what you use. Anything a book already holds always shows.')];
 for(const [k,label,desc] of FEATURES)rows.push(box(k,featureOn(k),label,desc,v=>setOption('features',{...opts.features,[k]:v})));
 rows.push(el('h3','','Writing'),
  box('markdown',opts.markdown,'Markdown emphasis','*italic* and **bold** become italic and bold as you type.',v=>setOption('markdown',v)),
  box('nbspMarks',opts.nbspMarks,'Non-breaking marks','Tint the spaces and hyphens that hold a line together.',v=>setOption('nbspMarks',v)));
 if(onMac)rows.push(box('pressHold',opts.pressHold,'Press and hold for accents','Hold a letter for é, ñ, ç and the rest. Off, held keys repeat.',v=>setOption('pressHold',v)));
 rows.push(pick('writingStyle','New books open to',[['pantser','Explorer: blank page'],['plotter','Architect: outline first']],v=>setOption('writingStyle',v)),
  pick('countUnit','Count',[['words','Words'],['chars','Characters']],changeCount));
 if(featureOn('exports'))rows.push(box('chapterTitles',opts.chapterTitles,'Chapter titles only','Exports show a chapter’s own title without “Chapter 7” before it.',v=>setOption('chapterTitles',v)));
 rows.push(el('h3','','Language and size'));
 if(languages.length>1)rows.push(pick('uiLanguage','Interface language',languages,v=>setOption('uiLanguage',v,'The walkthrough stays in English.')));
 rows.push(pick('spellLanguage','Spellcheck language',[['en-US','English (United States)'],['en-GB','English (United Kingdom)'],...dictionaries],v=>setOption('spellLanguage',v)),
  group('Custom dictionaries',act('addDictionary','Add…',addDictionary),...(dictionaries.length?[act('showFolder','Show folder',()=>$('optNote').textContent='The app will open the dictionary folder here.')]:[])),
  group('Interface size',act('smaller','−',()=>zoomUi(-1),'Smaller'),el('output','',Math.round(opts.uiZoom*100)+'%'),act('larger','+',()=>zoomUi(1),'Larger'),act('resetSize','Reset',()=>zoomUi(0))));
 panel.replaceChildren(...rows);panel.scrollTop=at;
 if(focused)panel.querySelector('[data-opt="'+focused+'"]')?.focus({preventScroll:true})
}
function zoomUi(step){
 const next=step?Math.round(Math.min(UI_MAX,Math.max(UI_MIN,opts.uiZoom+step/10))*10)/10:1;
 if(next!==opts.uiZoom)setOption('uiZoom',next,'Interface size '+Math.round(next*100)+'%.')
}
function changeCount(to){
 const apply=()=>{Goals.endForCount();setOption('countUnit',to)},{daily,book:bookGoal}=Goals.set,today=Goals.today;
 if(!daily&&!bookGoal&&!Goals.hasPast&&!Goals.sprint&&!today.w)return apply();
 paintOptions(); // shows the current unit until the writer confirms
 const word=to==='chars'?'characters':'words',old=to==='chars'?'words':'characters',facts=el('ul','facts'),row=el('div','actions');
 facts.append(el('li','','Your story is recounted now. The writing does not change.'));
 const written=u=>{const n=today[u];return n.toLocaleString('en-US')+' '+(u==='c'?'character':'word')+(n===1?'':'s')},[from,into]=to==='chars'?['w','c']:['c','w'];
 if(today.w)facts.append(el('li','','Today’s '+written(from)+' become '+written(into)+'.'));
 for(const [name,n] of [['daily',daily],['book',bookGoal]])if(n)facts.append(el('li','','Your '+name+' goal stays '+n.toLocaleString('en-US')+', now counted in '+word+'.'));
 if(Goals.hasPast)facts.append(el('li','','Past days keep the numbers they have, counted in '+old+'.'));
 if(Goals.sprint)facts.append(el('li','','Your running sprint ends.'));
 row.append(button('Cancel','',()=>dlg.close()),button('Count '+word,'primary',()=>{dlg.close();apply()}));
 const dlg=ask('Count '+word+' instead?',facts,row);row.firstChild.focus()
}
function addDictionary(){
 const list=el('select'),label=el('label','','Sample files'),alert=el('p','alert'),row=el('div','actions');alert.setAttribute('role','alert');
 for(const [v,t] of [['ml','ml_IN.dic · Malayalam'],['','notes.dic · not a dictionary']]){const o=el('option','',t);o.value=v;list.append(o)}
 label.append(list);
 row.append(button('Cancel','',()=>dlg.close()),button('Add','primary',()=>{
  if(!list.value){alert.textContent='That dictionary could not be loaded. Your spellcheck language has not changed.';return}
  if(!dictionaries.length)dictionaries.push(['ml','Malayalam (added)']);dlg.close();setOption('spellLanguage','ml','Spellcheck: Malayalam.')
 }));
 const dlg=ask('Add a dictionary',label,alert,row);list.focus()
}
function openOptions(){
 const d=$('options');if(d.open)return $('optPanel').focus();
 closeList();$('optNote').textContent='';$('optPanel').scrollTop=0;paintOptions();d.showModal();paintUnsaved();$('optDone').focus()
}
function wireOptions(){
 const d=$('options');$('optDone').onclick=()=>d.close();$('optRetry').onclick=$('optRetryBar').onclick=retryOptions;
 d.onclose=()=>{paintUnsaved();backToPage()};
 d.oncancel=e=>{if(e.target===d&&composing)e.preventDefault()};
 d.onkeydown=e=>{
  Goals.wrapTab(e,d)
 };
 document.addEventListener('compositionstart',()=>composing=true);document.addEventListener('compositionend',()=>composing=false)
}
// Focus mode is the one sample effect: it dims all but the current paragraph.
function markParagraph(){
 if(!root.classList.contains('focusMode'))return;
 let n=getSelection().anchorNode;const f=fieldOf(n);if(!f||!f.classList.contains('body'))return;
 while(n!==f&&n.parentNode!==f)n=n.parentNode;
 document.querySelectorAll('.current').forEach(p=>p.classList.remove('current'));if(n!==f&&n.classList)n.classList.add('current')
}
