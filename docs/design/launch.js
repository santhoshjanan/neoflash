// T1 review states: launch order, text links and NEO import. Fictional data only.
// Nothing here reads or writes a file. The pickers list sample paths.
const files={
 'D:\\Writing\\Rain\\മഴ.txt':'മഴ തുടങ്ങിയപ്പോൾ അവൾ ജനൽ തുറന്നു.',
 'D:\\Writing\\Letters\\മഴ.txt':'പ്രിയപ്പെട്ട മേരി, ഇവിടെ മഴയാണ്. I will write again on Sunday.',
 'E:\\Backup\\The Last Ferry.txt':'The last ferry left at six.',
 'D:\\Downloads\\scan.txt':null
};
const stem=path=>path.split('\\').pop().replace(/\.txt$/i,'');
const everyBook=()=>library.flatMap(r=>r.books);
function linked(path,art){
 const b=draft(stem(path),art||illustrations[everyBook().length%illustrations.length],0,0,'Chapter One',files[path]||'');
 b.path=path;b.words=b.opening.split(/\s+/).filter(Boolean).length;return b
}
function dialog(title,...content){
 const d=$('editItem');d.replaceChildren(el('h2','',title),...content);
 if(!d.open)d.showModal();return d
}
function alertLine(message){const n=el('p','alert',message);n.setAttribute('role','alert');return n}

// Stands in for the system file picker. done(path) returns an error to show, or nothing.
function picker(title,done){
 const d=$('editItem'),problem=el('div','');
 const rows=Object.keys(files).map(path=>action(path,'shelf-edit path',()=>{
  const error=files[path]===null?stem(path)+'.txt is not readable as UTF-8 text. Nothing was added or changed.':done(path);
  if(error)problem.replaceChildren(alertLine(error));else d.close()
 }));
 dialog(title,el('p','note','Sample files for this review'),...rows,problem,action('Cancel','',()=>d.close()))
}
function openText(){
 picker('Open a text file',path=>{
  let b=everyBook().find(b=>b.path===path);
  if(!b){b=linked(path);library[0].books.push(b)}
  openDraft(b)
 })
}
function locate(b){
 picker('Locate '+b.title,path=>{
  const other=everyBook().find(x=>x!==b&&x.path===path);
  if(other)return 'That file is already on your Bookshelf as '+other.title+'.';
  b.path=path;b.missing=false;openDraft(b)
 })
}
function removeLink(r,b){r.books.splice(r.books.indexOf(b),1);if(current===b)current=null;renderShelf();$('query').focus()}
function missingBook(r,b){
 const d=$('editItem');
 dialog('File not found',el('p','',b.title+' was last opened from'),el('p','path',b.path),
  action('Locate…','shelf-edit',()=>{d.close();locate(b)}),
  action('Remove from Bookshelf','shelf-edit',()=>{d.close();removeLink(r,b)}),
  el('p','note','Removing the book never deletes the file.'),action('Close','',()=>d.close()))
}
// Shortest folder path that separates linked books sharing a title.
function place(b){
 const twins=everyBook().filter(x=>x!==b&&x.path&&x.title===b.title);
 if(!b.path||!twins.length)return '';
 const folder=(x,n)=>x.path.split('\\').slice(0,-1).slice(-n).join('\\');
 let n=1;while(n<9&&twins.some(x=>folder(x,n)===folder(b,n)))n++;
 return folder(b,n)
}

let importFails=location.hash==='#import';
function importNeo(){
 const d=$('editItem'),problem=el('div',''),buttons=el('div','actions');
 const copy=action('Make a copy','primary',()=>{
  if(importFails){
   importFails=false;copy.textContent='Retry';
   problem.replaceChildren(alertLine('The copy could not be finished. Nothing was added to your Bookshelf and your original library was not changed.'));return
  }
  const books=[draft('Salt and Cedar','leaves',18400,60000,'The Orchard','The orchard had been sold twice before anyone thought to ask the trees.'),draft('കടൽ','ferry',5200,0,'തിര','കടൽ അന്ന് ശാന്തമായിരുന്നു.')];
  books.forEach(b=>b.copy=true);library.push({name:'NEO Library',books});
  $('query').value='';d.close();renderShelf();focusBook(books[0])
 });
 buttons.append(action('Cancel','',()=>d.close()),copy);
 dialog('Import a NEO library',el('p','','NeoFlash makes a separate working copy. Your original NEO library stays untouched.'),
  el('p','note','Original'),el('p','path','D:\\NEO Library'),el('p','note','Working copy'),el('p','path','D:\\NeoFlash\\NEO Library'),problem,buttons);
 copy.focus()
}

// Setup is complete everywhere except a new library, a retry and the recovery case.
let setupDone=!['','#looks','#setup-retry','#recovery','#new-writer'].includes(location.hash);
let setupFails=location.hash==='#setup-retry';
function completeSetup(skip){
 const problem=$(skip?'skipProblem':'startProblem');
 if(setupFails){
  setupFails=false;$(skip?'skip':'start').textContent='Retry';
  problem.replaceChildren(alertLine('Your choices could not be saved. They are still here. Check that the NeoFlash settings folder can be written to, then retry.'));return
 }
 problem.replaceChildren();
 if(skip){$('author').value=$('pen').value='';choose(false)}
 const replay=setupDone;setupDone=true;
 if(replay&&current)return go('studio');
 if(everyBook().length)return go('shelf');
 const b=draft('Untitled',illustrations[0]);library[0].books.push(b);['#new-writer','#return','#my-shelf'].includes(location.hash)?Journey.begin(b):openDraft(b)
}

function status(message,ok){$('state').textContent=message;$('mark').textContent=ok?'✓':'!';$('saveAs').hidden=!current?.unsaved}
function saveDraft(then){
 promptName('Save draft as','മഴ രാത്രി',name=>{
  current.title=name;current.path='D:\\Writing\\'+name+'.txt';current.unsaved=false;
  current.content=$('bodytext').innerHTML;library[0].books.push(current);
  document.querySelector('#studio header .center').textContent=name;status('Saved',true);then?.()
 },'Save')
}
function toShelf(){
 const next=()=>go(setupDone?'shelf':'welcome');
 if(!current?.unsaved)return next();
 const d=$('editItem'),buttons=el('div','actions');
 buttons.append(action('Keep writing','',()=>d.close()),action('Save as…','primary',()=>{d.close();saveDraft(next)}));
 dialog('Save this draft first?',el('p','','The recovered draft has no file yet. Save it before you leave the page.'),buttons)
}
function showMissingLast(b){
 $('lostTitle').textContent=b.title+' can’t be found';$('lostPath').textContent=b.path;
 $('lostLocate').onclick=()=>locate(b);go('lost');$('lostLocate').focus()
}

// Launch order: recovery, then the last book, then setup or the Bookshelf.
function launch(){
 const h=location.hash;if(Journey.launch(h))return;
 if(['#missing','#recovery'].includes(h)){ferry.path='D:\\Writing\\Novel\\The Last Ferry.txt';ferry.missing=true}
 if(h==='#links'){
  const gone=linked('F:\\Drafts\\Harbour Notes.txt','atlas');gone.missing=true;
  library[0].books=[ferry,linked('D:\\Writing\\Rain\\മഴ.txt','rain'),linked('D:\\Writing\\Letters\\മഴ.txt','moon'),
   linked('D:\\Writing\\മഴ പെയ്യുന്ന രാത്രിയിലെ അവസാനത്തെ കടത്തുവള്ളവും കാത്തിരുന്നവരും.txt','house'),gone]
 }
 if(h==='#recovery'){
  const b=draft('Untitled draft','rain',0,0,'Chapter One','രാത്രി മുഴുവൻ മഴ പെയ്തു. By morning the road to the ferry had gone.');
  b.unsaved=true;openDraft(b);status('Recovered draft',false);return
 }
 if(h==='#missing')return showMissingLast(ferry);
 if(h==='#returning'||h==='#focus'){
  openDraft(ferry);status('Saved',true);
  const p=$('bodytext').children[1];getSelection().collapse(p.firstChild,p.firstChild.length);$('bodytext').focus();
  if(h==='#focus')$('studio').classList.add('writing');return
 }
 if(h==='#studio')return go('studio');
 if(h==='#looks')return go('looks');
 if(!setupDone)return go('welcome');
 go('shelf');if(h==='#import')importNeo()
}
