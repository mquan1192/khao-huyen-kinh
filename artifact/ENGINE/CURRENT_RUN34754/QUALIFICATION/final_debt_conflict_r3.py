from __future__ import annotations
from pathlib import Path
import yaml
ROOT=Path(__file__).resolve().parents[2]
PROFILE='GRAND_QUALIFICATION_VII_FINAL_DEBT_CONFLICT_V1'

def load():
 debt=yaml.safe_load((ROOT/'CURRENT_RUN34454/REGISTRIES/DEBT_REGISTRY_V14_RUN34454.yaml').read_text(encoding='utf-8'))
 conf=yaml.safe_load((ROOT/'CURRENT_RUN32054/REGISTRIES/CONFLICT_REGISTRY_V6_RUN32054.yaml').read_text(encoding='utf-8'))
 cap=yaml.safe_load((ROOT/'CURRENT_RUN34454/REGISTRIES/CAPABILITY_MATRIX_V14_RUN34454.yaml').read_text(encoding='utf-8'))
 return debt,conf,cap

def matrix()->dict:
 debt,conf,cap=load()
 ids=[x['id'] for x in debt.get('debts',[])]
 conflict_ids=[x['id'] for x in conf.get('conflicts',[])]
 return {
  'state':'FINAL_DEBT_CONFLICT_MATRIX_READY',
  'profile':PROFILE,
  'debt_count':len(ids),'debt_ids':ids,
  'conflict_count':len(conflict_ids),'conflict_ids':conflict_ids,
  'conflict_policies':{x['id']:x['policy'] for x in conf.get('conflicts',[])},
  'majority_resolution':False,
  'external_evidence_debt_preserved':debt.get('external_evidence_debt')=='PRESERVED',
  'sequence_empirical_state':cap['capabilities']['sequence_intelligence']['empirical_state'],
  'contract_repairs':[{'id':'FENGSHUI_LEGACY_AUTO_EXECUTE_SEMANTICS','state':'NORMALIZED_IN_Q3','domain_rule_changed':False}],
 }
