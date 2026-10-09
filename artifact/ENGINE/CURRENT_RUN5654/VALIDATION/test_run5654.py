import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN5654'/'FORECAST'))
from p4_closure import *
def test_01_evidence_pass(): assert paired_evidence([2,2,2],[1,1,1]).status.startswith('EVIDENCE')
def test_02_evidence_fail(): assert paired_evidence([1,1,1],[1,1,1]).status=='NO_RELIABLE_BASIS'
def test_03_unpaired(): assert paired_evidence([1],[]).reason=='INSUFFICIENT_OR_UNPAIRED'
def test_04_winfrac(): assert paired_evidence([2,2,0],[1,1,1],min_win_fraction=.9).status=='NO_RELIABLE_BASIS'
def test_05_mean(): assert paired_evidence([2,2],[1,1]).model_mean==2
def test_06_base(): assert paired_evidence([2,2],[1,1]).baseline_mean==1
def test_07_gate_closed():
 e=paired_evidence([1],[1]);assert p4_gate(forecast_frozen=True,equal_budget_baseline=True,chronology_safe=True,evidence=e)['status']=='P4_CLOSED_CANDIDATE'
def test_08_freeze_block():
 e=paired_evidence([1],[1]);assert 'FORECAST_NOT_FROZEN_PRE_OUTCOME' in p4_gate(forecast_frozen=False,equal_budget_baseline=True,chronology_safe=True,evidence=e)['blockers']
def test_09_budget_block():
 e=paired_evidence([1],[1]);assert 'BASELINE_NOT_EQUAL_BUDGET' in p4_gate(forecast_frozen=True,equal_budget_baseline=False,chronology_safe=True,evidence=e)['blockers']
def test_10_leak_block():
 e=paired_evidence([1],[1]);assert 'CHRONOLOGY_LEAKAGE_RISK' in p4_gate(forecast_frozen=True,equal_budget_baseline=True,chronology_safe=False,evidence=e)['blockers']
def test_11_no_probability_uncalibrated():
 e=paired_evidence([2],[1]);assert not p4_gate(forecast_frozen=True,equal_budget_baseline=True,chronology_safe=True,evidence=e)['claim_probability']
def test_12_probability_requires_evidence():
 e=paired_evidence([1],[1]);assert not p4_gate(forecast_frozen=True,equal_budget_baseline=True,chronology_safe=True,evidence=e,probability_calibrated=True)['claim_probability']
def test_13_probability_allowed_only_calibrated():
 e=paired_evidence([2],[1]);assert p4_gate(forecast_frozen=True,equal_budget_baseline=True,chronology_safe=True,evidence=e,probability_calibrated=True)['claim_probability']
def test_14_block_claim_false():
 e=paired_evidence([2],[1]);assert not p4_gate(forecast_frozen=False,equal_budget_baseline=True,chronology_safe=True,evidence=e,probability_calibrated=True)['claim_probability']
