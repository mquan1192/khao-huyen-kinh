from pathlib import Path
import json,yaml
ROOT=Path(__file__).parents[2]

def load_state():
    m=json.loads((ROOT/'CURRENT_RUN32054/META/TERMINAL_MANIFEST_SNAPSHOT_RUN32054.json').read_text(encoding='utf-8'))
    cap=yaml.safe_load((ROOT/'CURRENT_RUN32054/REGISTRIES/CAPABILITY_MATRIX_V6_RUN32054.yaml').read_text(encoding='utf-8'))
    debt=yaml.safe_load((ROOT/'CURRENT_RUN32054/REGISTRIES/DEBT_REGISTRY_V6_RUN32054.yaml').read_text(encoding='utf-8'))
    conf=yaml.safe_load((ROOT/'CURRENT_RUN32054/REGISTRIES/CONFLICT_REGISTRY_V6_RUN32054.yaml').read_text(encoding='utf-8'))
    return m,cap,debt,conf

def qualify():
    m,cap,debt,conf=load_state()
    checks={
      'active_line_is_v0': str(m.get('active_line','')).startswith('V0.'),
      'canonical_promotion_false': m.get('canonical_promotion') is False,
      'release_action_none': m.get('release_action')=='NONE',
      'empirical_honesty': cap['capabilities']['sequence_intelligence']['empirical_state']=='NO_RELIABLE_BASIS_NO_REAL_DATASET',
      'prediction_honesty': cap['capabilities']['sequence_intelligence']['predictive_state']=='NO_RELIABLE_PREDICTIVE_SIGNAL',
      'historical_calendar_blocked': cap['capabilities']['historical_vietnam_calendar']['state']=='BLOCKED_BY_TABLE',
      'majority_vote_false': cap['capabilities']['unified_consultation']['majority_vote'] is False,
      'conflicts_preserved': len(conf['conflicts'])>=5,
      'debt_preserved': len(debt['debts'])>=6,
      'run32055_unopened': not bool(m.get('run32055_opened',False)),
    }
    return {'state':'DEVELOPMENT_CHECKPOINT_VERIFIED' if all(checks.values()) else 'TERMINAL_BLOCKED','checks':checks,'capability_matrix':cap,'debt':debt,'conflicts':conf,'release':False,'promotion':False}
