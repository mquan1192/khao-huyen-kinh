from __future__ import annotations
from pathlib import Path
import importlib.util,sys,yaml
ROOT=Path(__file__).resolve().parents[2]
PROFILE='GRAND_QUALIFICATION_VII_R3'

def _load(name,p):
 s=importlib.util.spec_from_file_location(name,p);m=importlib.util.module_from_spec(s);sys.modules[name]=m;s.loader.exec_module(m);return m
DC=_load('r3_dc',ROOT/'CURRENT_RUN34754/QUALIFICATION/final_debt_conflict_r3.py')
TR=_load('r3_tr',ROOT/'CURRENT_RUN34754/QUALIFICATION/terminal_repro_r3.py')

def qualify()->dict:
 cap=yaml.safe_load((ROOT/'CURRENT_RUN34454/REGISTRIES/CAPABILITY_MATRIX_V14_RUN34454.yaml').read_text(encoding='utf-8'))
 reg=yaml.safe_load((ROOT/'CURRENT_RUN34754/REGISTRIES/LR_R_R3_GRAND_QUALIFICATION_VII.yaml').read_text(encoding='utf-8'))
 terminal=yaml.safe_load((ROOT/'CURRENT_RUN34754/META/TERMINAL_STATE_RUN34754.yaml').read_text(encoding='utf-8'))
 dc=DC.matrix();tr=TR.replay()
 checks={
  'active_line_v0_dev':str(reg.get('active_line','')).startswith('V0.'),
  'six_debts_preserved':dc['debt_count']==6,
  'five_domain_conflicts_preserved':dc['conflict_count']>=5 and dc['majority_resolution'] is False,
  'adversarial_all_contained':tr['adversarial_all_contained'] is True,
  'consultation_qualified_bounded':tr['consultation_state']=='GRAND_CONSULTATION_QUALIFIED',
  'sequence_no_real_dataset':tr['sequence_empirical_state']=='NO_RELIABLE_BASIS_NO_REAL_DATASET',
  'sequence_predictive_honesty':cap['capabilities']['sequence_intelligence']['predictive_state']=='NO_RELIABLE_PREDICTIVE_SIGNAL',
  'consultation_no_vote_execute':cap['capabilities']['unified_consultation']['majority_vote'] is False and cap['capabilities']['unified_consultation']['auto_execute'] is False,
  'release_none':reg['hard_boundaries']['release'] is False and reg['hard_boundaries']['canonical_promotion'] is False,
  'next_run_unopened':terminal['next_run']==34755 and terminal['run34755_opened'] is False and terminal['next_horizon_approved'] is False,
 }
 return {'state':'GRAND_QUALIFICATION_VII_PASS' if all(checks.values()) else 'GRAND_QUALIFICATION_VII_BLOCKED','profile':PROFILE,'checks':checks,'debt_conflict':dc,'terminal_repro':tr,'release':False,'canonical_promotion':False,'empirical_validation':False}
