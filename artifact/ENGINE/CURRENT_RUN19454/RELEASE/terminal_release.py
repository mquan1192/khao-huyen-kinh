def terminal_state(all_gates=True,admin_approved=False):
 if not all_gates:return 'RELEASE_BLOCKED_WITH_EXACT_BLOCKERS'
 if admin_approved:return 'STANDALONE_RESEARCH_RELEASE_APPROVED'
 return 'RELEASE_CANDIDATE_VERIFIED'
def next_run_opened():return False
def continuation():return 'REPLAN_REQUIRED_AFTER_APPROVED_HORIZON'
def canonical_promotion():return False
def empirical_state():return 'NO_RELIABLE_BASIS_NO_REAL_DATASET'
