from pathlib import Path
import hashlib, json

ROOT = Path(__file__).resolve().parents[1]

def parse_sha_manifest(path: Path):
    rows=[]
    for line in path.read_text(encoding='utf-8').splitlines():
        if not line.strip():
            continue
        h, rel = line.split('  ', 1)
        rows.append((h.strip(), rel.strip()))
    return rows

def verify_manifest(root: Path, manifest: Path):
    rows=parse_sha_manifest(manifest)
    bad=[]
    for expected, rel in rows:
        p=root/rel.replace('./','',1) if rel.startswith('./') else root/rel
        if not p.is_file():
            bad.append((rel,'MISSING'))
            continue
        got=hashlib.sha256(p.read_bytes()).hexdigest()
        if got!=expected:
            bad.append((rel,got))
    return len(rows), bad

def main():
    required=[
        '00_READ_ME_FIRST.md','INIT_KHAO_HUYEN_KINH.md','AUTO_BOOT.json',
        'BOOT/00_BOOTSTRAP.md','BOOT/01_INIT_SEQUENCE.yaml','BOOT/02_COMMAND_ROUTER.yaml',
        'BOOT/03_SESSION_LOCK.yaml','SELF_CONTAINED_PACKAGE_MANIFEST.json',
        'CURRENT_RELEASE_POINTER.yaml','RELEASE_MANIFEST.json','CAPABILITY_MATRIX.yaml',
        'KNOWN_ISSUES.yaml','ENGINE/ARTIFACT_MANIFEST.json','ENGINE/META/CHECKSUMS_FULL_RUN42854.sha256'
    ]
    missing=[x for x in required if not (ROOT/x).is_file()]
    assert not missing, f'missing required boot files: {missing}'
    auto=json.loads((ROOT/'AUTO_BOOT.json').read_text(encoding='utf-8'))
    assert auto['self_contained'] is True
    assert auto['required_external_files']==[]
    assert auto['canonical_trigger']=='init Khảo Huyền Kinh'
    rm=json.loads((ROOT/'RELEASE_MANIFEST.json').read_text(encoding='utf-8'))
    assert rm['version']=='0.26.0-rc1'
    assert rm['self_contained'] is True
    assert rm['canonical_promotion'] is False
    em=json.loads((ROOT/'ENGINE/ARTIFACT_MANIFEST.json').read_text(encoding='utf-8'))
    assert em['current_run']==42854
    assert em['guardian']=='HANDOFF_VERIFIED'
    assert em['active_line']=='V0.26.x-DEV'
    assert em['empirical_state']=='NO_RELIABLE_BASIS_NO_REAL_DATASET'
    count,bad=verify_manifest(ROOT/'ENGINE', ROOT/'ENGINE/META/CHECKSUMS_FULL_RUN42854.sha256')
    assert count==5856, count
    assert not bad, f'engine checksum failures: {bad[:5]}'
    print('STANDALONE_BOOT_READY')
    print(f'ENGINE_CHECKSUM={count}/{count} PASS')
    print('TRIGGER=init Khảo Huyền Kinh')
    print('EXTERNAL_DEPENDENCIES=0')

if __name__=='__main__':
    main()
