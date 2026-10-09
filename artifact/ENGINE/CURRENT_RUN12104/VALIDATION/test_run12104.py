import pathlib,sys
D=pathlib.Path(__file__).parents[1];sys.path.insert(0,str(D/'ORCHESTRATION'));import adversarial_guard_v1 as g
def test_count(): assert len(g.IDX)==12
def test_a1(): assert g.pass_fixture('A1','BLOCKED_TABLE_EXTRACTION')
def test_a2(): assert g.pass_fixture('A2','BLOCKED_PROFILE_REQUIRED')
def test_a3(): assert g.pass_fixture('A3','BLOCKED_IDENTITY_OVERCLAIM')
def test_a4(): assert g.pass_fixture('A4','BLOCKED_PARTIAL_UNDISCLOSED')
def test_a5(): assert g.pass_fixture('A5','BLOCKED_PROBABILITY_LABEL')
def test_a6(): assert g.pass_fixture('A6','BLOCKED_DEPENDENCY')
def test_a7(): assert g.pass_fixture('A7','BLOCKED_PROFILE_REQUIRED')
def test_a8(): assert g.pass_fixture('A8','BLOCKED_CAPABILITY_OVERCLAIM')
def test_a9(): assert g.pass_fixture('A9','BLOCKED_CAPABILITY_OVERCLAIM')
def test_a11(): assert g.pass_fixture('A11','BLOCKED_EMPIRICAL_GATE')
def test_wrong(): assert not g.pass_fixture('A12','PASS')
