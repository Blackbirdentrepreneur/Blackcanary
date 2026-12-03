from pathlib import Path

import pytest

from blackcanary_lab.corpus import CorpusError, coverage_report, load_corpus
from blackcanary_lab.trials import make_trials

HEADER = "utt_id,speaker_id,path,transcript,language,condition,mic,consent_ref\n"


def write(tmp_path: Path, rows: str) -> Path:
    p = tmp_path / "corpus.csv"
    p.write_text(HEADER + rows, encoding="utf-8")
    return p


def test_load_and_coverage(tmp_path):
    p = write(
        tmp_path,
        "u1,s1,a.wav,hello,en,clean,builtin,LibriSpeech CC-BY-4.0\n"
        "u2,s1,b.wav,hola,es,noisy,headset,consent-0001\n"
        "u3,s2,c.wav,hi,en,clean,builtin,consent-0002\n",
    )
    utts = load_corpus(p, check_files=False)
    assert [u.utt_id for u in utts] == ["u1", "u2", "u3"]
    cov = coverage_report(utts)
    assert cov["speakers"] == 2
    assert any("speakers" in w for w in cov["warnings"])


def test_rejects_missing_consent(tmp_path):
    p = write(tmp_path, "u1,s1,a.wav,hello,en,clean,builtin,\n")
    with pytest.raises(CorpusError):
        load_corpus(p, check_files=False)


def test_rejects_duplicates(tmp_path):
    p = write(tmp_path, "u1,s1,a.wav,x,en,clean,m,c\nu1,s2,b.wav,y,en,clean,m,c\n")
    with pytest.raises(CorpusError):
        load_corpus(p, check_files=False)


def test_checks_files(tmp_path):
    p = write(tmp_path, "u1,s1,missing.wav,x,en,clean,m,c\n")
    with pytest.raises(CorpusError):
        load_corpus(p)


def test_trials_are_balanced_and_valid(tmp_path):
    rows = "".join(f"u{s}{i},s{s},a.wav,x,en,clean,m,c\n" for s in range(4) for i in range(3))
    utts = load_corpus(write(tmp_path, rows), check_files=False)
    trials = make_trials(utts, max_nontarget_per_utt=5)
    spk = {u.utt_id: u.speaker_id for u in utts}
    for t in trials:
        assert t.enroll_utt != t.test_utt
        assert t.target == int(spk[t.enroll_utt] == spk[t.test_utt])
    assert sum(t.target for t in trials) == 4 * 3 * 2  # permutations within speaker
    assert make_trials(utts, 5, seed=0) == make_trials(utts, 5, seed=0)
