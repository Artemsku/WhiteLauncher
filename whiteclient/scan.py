from pathlib import Path
import re,zipfile,struct,json
root=Path(__file__).resolve().parents[2]
import os
g=Path(os.environ.get('WHITECLIENT_DATA_DIR',root.parent/'OneClient'))/'.minecraft'
c=g.parent/'clusters/1.8.9 Fabric'
p=next((c/'mods').glob('polyplus*.jar'))
work=root/'tmp/client189'
work.mkdir(exist_ok=True)
def const(b):
 i=10;ss={};idx=[];k=1
 while k<int.from_bytes(b[8:10],'big'):
  x=b[i];i+=1
  if x==1:
   n=int.from_bytes(b[i:i+2],'big');i+=2;ss[k]=b[i:i+n].decode('utf8','replace');i+=n
  else:
   if x==8:idx.append(int.from_bytes(b[i:i+2],'big'))
   i+={3:4,4:4,5:8,6:8,7:2,8:2,9:4,10:4,11:4,12:4,15:3,16:2,17:4,18:4,19:2,20:2}[x]
   if x in (5,6):k+=1
  k+=1
 return [ss[x] for x in idx]
def display(t):
 return (1<len(t)<290 and re.search('[a-zA-Z]',t) and not re.search(r'(\.kt[:#]|\.java:|org\.|net\.|[0-9]@[0-9]|[\\/{}<>]|^([A-Z]+\(|https?|assets|androidx|java\.|kotlin|[a-zA-Z]+[._:]?[a-zA-Z]*[._][\w.]+$)|\x00|\n|\.png|\.svg|\.json|\$|[a-z][A-Z][a-z])',t.replace('OneClient','Client').replace('WhiteClient','Client').replace('OneConfig','Config').replace('PolyPlus','Plus')) and (re.search('[a-zA-Z] [a-zA-Z]|^[A-Z][a-z]{1,}',t) or 'OneClient' in t))
if __name__=='__main__':
 z=zipfile.ZipFile(p);data={}
 for x in z.namelist():
  if x.startswith('org/polyfrost/polyplus/client/') and x.endswith('.class'):
   ts=const(z.read(x))
   if ('/gui/' in x or 'Config' in x or 'Onboarding' in x) and not any(q in x.lower() for q in ['/menuwardrobe','/wardrobe','/marketplace','/news/','/legal/']):
    texts=[t for t in ts if display(t)]
    if texts:data[x[:-6]]=texts
 (work/'screen.json').write_text(json.dumps(data,ensure_ascii=False),encoding='utf8')
 print(len(data),len(set(t for v in data.values() for t in v)))
