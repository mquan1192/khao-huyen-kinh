from pathlib import Path
import json,yaml,hashlib,importlib.util,sys
ROOT=Path(__file__).resolve().parents[1]; ENGINE=ROOT/'ENGINE'
checks={}
def mark(k,v): checks[k]=bool(v)
m=json.loads((ROOT/'RELEASE_MANIFEST.json').read_text())
mark('version',m['version']=='0.26.0-rc1'); mark('approved',m['user_release_approved'] is True); mark('not_stable',m['stable_release'] is False); mark('no_canonical',m['canonical_promotion'] is False); mark('no_predictive',m['predictive_claim'] is False)
c=yaml.safe_load((ROOT/'CAPABILITY_MATRIX.yaml').read_text()); mark('six_exclusions',len(c['excluded_capabilities'])==6); mark('fail_closed',c['global_boundaries']['unsupported_capability_behavior']=='FAIL_CLOSED')
i=yaml.safe_load((ROOT/'KNOWN_ISSUES.yaml').read_text()); mark('six_debts_documented',len(i['external_debts'])==6)
em=json.loads((ENGINE/'ARTIFACT_MANIFEST.json').read_text()); mark('engine_run42854',int(em['through_run'])==42854); mark('engine_release_none',em['release_action']=='NONE'); mark('engine_no_canonical',em['canonical_promotion'] is False); mark('engine_empirical_blocked',em['empirical_state']=='NO_RELIABLE_BASIS_NO_REAL_DATASET')
p=ENGINE/'CURRENT_RUN18004/RELEASE/standalone_boot.py'; spec=importlib.util.spec_from_file_location('rcboot',p); mod=importlib.util.module_from_spec(spec); spec.loader.exec_module(mod); b=mod.boot(ENGINE); mark('engine_cold_boot',b.get('status')=='STANDALONE_BOOT_READY')
api=ROOT/'RUNTIME/rc_public_api.py'; spec=importlib.util.spec_from_file_location('rcapi',api); rm=importlib.util.module_from_spec(spec); spec.loader.exec_module(rm); mark('rc_health',rm.health()['status']=='RC_READY'); mark('usable_route',rm.route('ziwei')['status']=='RC_ROUTE_READY'); mark('excluded_route',rm.route('trach_nhat_full_60_day_table')['status']=='RC_ROUTE_BLOCKED'); mark('unknown_route',rm.route('not_a_capability')['status']=='UNKNOWN_CAPABILITY_BLOCKED')
failed=[k for k,v in checks.items() if not v]
print(json.dumps({'status':'PASS' if not failed else 'FAIL','checks':checks,'failed':failed},ensure_ascii=False,indent=2))
sys.exit(0 if not failed else 1)
