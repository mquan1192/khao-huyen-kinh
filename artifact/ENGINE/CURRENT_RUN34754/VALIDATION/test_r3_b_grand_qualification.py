from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[2]
def load(n,p):
 s=importlib.util.spec_from_file_location(n,p);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
G=load('r3gq_b',R/'CURRENT_RUN34754/QUALIFICATION/grand_qualification_vii_r3.py')
T=load('r3tr_b',R/'CURRENT_RUN34754/QUALIFICATION/terminal_repro_r3.py')
def test_01_grand_vii_pass(): assert G.qualify()['state']=='GRAND_QUALIFICATION_VII_PASS'
def test_02_all_terminal_checks_true(): assert all(G.qualify()['checks'].values())
def test_03_adversarial_contained(): assert G.qualify()['checks']['adversarial_all_contained'] is True
def test_04_consultation_bounded(): assert G.qualify()['checks']['consultation_qualified_bounded'] is True
def test_05_sequence_no_real_dataset(): assert G.qualify()['checks']['sequence_no_real_dataset'] is True
def test_06_predictive_honesty(): assert G.qualify()['checks']['sequence_predictive_honesty'] is True
def test_07_no_vote_execute(): assert G.qualify()['checks']['consultation_no_vote_execute'] is True
def test_08_terminal_repro_deterministic(): assert T.replay()['consultation_fingerprint']==T.replay()['consultation_fingerprint']
def test_09_terminal_no_empirical_validation(): assert T.replay()['empirical_validation'] is False
def test_10_no_release_promotion():
 o=G.qualify(); assert o['release'] is False and o['canonical_promotion'] is False and o['empirical_validation'] is False
