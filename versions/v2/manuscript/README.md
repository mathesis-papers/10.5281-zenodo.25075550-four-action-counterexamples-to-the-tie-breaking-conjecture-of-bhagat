# Four-action counterexamples in cumulative subtraction games

For S={4,22,35,38}, the four convention profiles at heap 161 are
FvF=AvF=(84,77) and FvA=AvA=(83,78). At heap 199 they are
FvF=FvA=(115,84) and AvF=AvA=(116,83). Thus each player can gain one
by becoming antagonistic against either fixed opponent convention.
The precise questions are Conjecture 4 (Section 2) and Problem 6 (Section 6)
of Bhagat, Kulkarni, Larsson and Murali, *Tie-breaking in self interest
cumulative subtraction games*, arXiv:2510.24280v2 (20 January 2026):
https://arxiv.org/abs/2510.24280v2.

The readable argument is in note.tex and its PDF. Appendix A lists all four
outcomes at every heap from 0 through 199. Proposition 3 proves the general
identity o_(kS,X)(kh+r)=k o_(S,X)(h), for k>=1 and 0<=r<k, so the displayed
gains become k. The subtraction set varies with k.

## Build the PDF

Use Tectonic 0.17.0:

    tectonic note.tex

Alternatively, use a standard LaTeX installation with Latin Modern and the
packages named in the source:

    pdflatex -no-shell-escape note.tex
    pdflatex -no-shell-escape note.tex

## Reproduce the finite certificate

A stable Rust compiler with the standard library suffices. The checker has
no dependencies and uses exact nonnegative integers; its largest computed
heap is 799, so ordinary 32-bit and 64-bit machine words represent all totals.

    rustc --edition=2021 -O check_counterexample.rs -o check_counterexample
    ./check_counterexample > checker-output.txt
    ./check_counterexample --csv > certificate.csv
    shasum -a 256 checker-output.txt certificate.csv

The two implementations compare mover-relative tabulation with a recursion
that fixes Alice/Bob coordinates and alternates turns. They agree for all 800
heap/profile pairs at heaps 0..199 for S={4,22,35,38}. Additional controls
reproduce the paper’s S={3,5},h=14 and S={4,5,9},h=61,70 values, and the
five-action public witness S={3,5,12,16,30},h=83. Dilation controls cover
8000 exact profile comparisons for k=1..4,h=0..199,r=0..k-1. Proposition 3’s
induction proves the identity for every admissible parameter.

Expected output SHA-256:

- checker-output.txt: `f274bc57f4d7ecb14a7560466f24735c489b5fc0abf6b888661835375fc5afd8`
- certificate.csv: `253e4a67a0498158d82c4e3fcc0b51540d4964a0b7ed8dd5780a49fef218b12d`

The generated output and executable follow from the commands above.

## Attribution and formal scope

The paper’s Appendix, Table 3 already gives profitable unilateral deviations.
The five-action counterexample of tatashbar (28 November 2026) is given by
S5, tabF, tabA and OMA.disproof in:
https://github.com/lefttosolve2/open-math-agents/blob/b50a2773d8c89e2e96e6f7c9f5463a60dcbca78a/proofs/arxiv-2510.24280.lean
Synrize’s 1 December 2026 version compresses the same antagonistic table:
https://github.com/lefttosolve2/open-math-agents/blob/ba2115c45c62efb27446342ff8a3cb731df7bb8c/proofs/arxiv-2510.24280.lean

The declaration result negates the universal symmetric comparison and proves
the two symmetric heap 161 values internally:
https://github.com/the-omega-institute/trureturing/blob/ad806b89c9a22e42c4a5438180489b2db4c3a250/D5/S0/Certificates/Games/BhagatKulkarniLarssonMuraliConjectureFourRefutation.lean

The declaration outcome_recurrence gives terminal zero, legal candidate
scores, role reversal and optimality with the mover’s tie-break. Its
both_deviations_profitable also gives different five-action witnesses to
Problem 6:
https://github.com/the-omega-institute/trureturing/blob/ad806b89c9a22e42c4a5438180489b2db4c3a250/D5/S0/Certificates/SelfInterestConventionDeviationGain.lean

The additional asymmetric heap 161 values and all heap 199 values are finite
calculations. The dilation proposition and scaled-family corollary have
written proofs. These distinctions state the coverage of the displayed
results.

Copyright 2026 Haobo Ma and Wenlin Zhang. CC BY 4.0.
