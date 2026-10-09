"""Optional external persona loader. Integrity validation is NOT owner authentication."""
import argparse, hashlib, json, zipfile
from pathlib import Path, PurePosixPath

def digest(data):
    return hashlib.sha256(data).hexdigest()

def read_package(path):
    with zipfile.ZipFile(path) as z:
        entries=[i for i in z.infolist() if not i.is_dir()]
        names=[i.filename for i in entries]
        if len(names)!=len(set(names)) or len(entries)>4096 or sum(i.file_size for i in entries)>128*1024*1024:
            raise ValueError('duplicate entries or package limits exceeded')
        for n in names:
            p=PurePosixPath(n)
            if p.is_absolute() or '..' in p.parts or '\\' in n or ':' in n:
                raise ValueError('unsafe archive path')
        data={i.filename:z.read(i) for i in entries}
    if '00_MANIFEST.json' not in data:
        prefixes={n.split('/')[0] for n in data}
        if len(prefixes)!=1:raise ValueError('one package root required')
        prefix=next(iter(prefixes))+'/'
        data={n[len(prefix):]:b for n,b in data.items()}
    manifest=json.loads(data['00_MANIFEST.json'])
    files=manifest['files']
    if set(files)!=set(data)-{'00_MANIFEST.json','SHA256SUMS.txt'}:
        raise ValueError('manifest coverage mismatch')
    for n,meta in files.items():
        if digest(data[n])!=meta['sha256'] or len(data[n])!=meta['bytes']:
            raise ValueError('manifest integrity mismatch: '+n)
    seen=set()
    for row in data['SHA256SUMS.txt'].decode('utf-8-sig').splitlines():
        h,n=row.split('  ',1)
        if n in seen or digest(data[n])!=h:raise ValueError('checksum mismatch')
        seen.add(n)
    if seen!=set(data)-{'SHA256SUMS.txt'}:raise ValueError('checksum coverage mismatch')
    return data,manifest

def resolve(project_id, zip_path=None, explicit_bind=False, dry=False, unbind=False, previous_provider=None):
    native={'project_id':project_id,'provider':'HOST_NATIVE','binding_valid':False,
            'native_presentation_disabled':False,'owner_authenticated':False,
            'status':'HOST_NATIVE','reason':'NO_ATTACHMENT','persona_surface':'REDUCED' if dry else 'NORMAL'}
    if unbind:
        native['reason']='EXPLICIT_UNBIND';return native
    if not zip_path or not Path(zip_path).is_file():
        if previous_provider and previous_provider!='HOST_NATIVE':
            native.update(status='EXTERNAL_SOURCE_MISSING',reason='REATTACH_REQUIRED')
        return native
    if not explicit_bind:
        native['reason']='NO_BIND_REQUEST';return native
    try:
        data,manifest=read_package(zip_path)
        binding=json.loads(data['ATTACHMENT_BINDING.json'])
        if binding['schema']!='EXTERNAL_PERSONA_BINDING_A1':raise ValueError('unsupported binding schema')
        if binding['persona_id']!=manifest['release']['id']:raise ValueError('persona identity mismatch')
        host=binding['hosts'].get(project_id)
        if not host:raise ValueError('unsupported project')
        runtime=binding['runtime'];adapter=host['adapter']
        if runtime not in data or adapter not in data:raise ValueError('runtime/adapter missing')
        if host.get('abi_module') and host['abi_module'] not in data:raise ValueError('ABI module missing')
        return {**native,'provider':binding['persona_id'],'status':'EXTERNAL_BOUND',
                'binding_valid':True,'native_presentation_disabled':True,'reason':'VERIFIED_ATTACHMENT_AND_BIND_REQUEST',
                'source_zip_sha256':digest(Path(zip_path).read_bytes()),'runtime_ref':runtime,
                'adapter_ref':adapter,'abi_module_ref':host.get('abi_module'),
                'host_resolver':host.get('host_resolver'),'project_compartment':'PROJECT:'+project_id,
                'read_compartments':['PUBLIC_PERSONAL','RELATIONSHIP_CORE','PROJECT:'+project_id],
                'domain_rules_unchanged':True,'owner_authenticated':False}
    except (OSError,ValueError,KeyError,TypeError,AttributeError,zipfile.BadZipFile,RuntimeError) as e:
        native.update(reason='INVALID_ATTACHMENT',detail=str(e));return native

if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--project',required=True);p.add_argument('--zip');p.add_argument('--bind',action='store_true')
    p.add_argument('--dry',action='store_true');p.add_argument('--unbind',action='store_true')
    args=p.parse_args()
    result=resolve(args.project,args.zip,args.bind,args.dry,args.unbind)
    print(json.dumps(result,ensure_ascii=False,indent=2))
    raise SystemExit(2 if result['reason']=='INVALID_ATTACHMENT' else 0)
