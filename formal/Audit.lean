import Stark
import Lean.Util.CollectAxioms

open Lean

-- Inspect the compiled declarations independently of the source's printed reports.
run_cmd do
  let required := [
    ``Stark.uniformFiber,
    ``Stark.uniformImage,
    ``Stark.affineLaw,
    ``Stark.constantNonzero,
    ``Stark.affineZeroCount,
    ``Stark.cancellationUnion,
    ``Stark.mixtureLaw,
    ``Stark.mixDegree,
    ``Stark.mixDiscrepancy,
    ``Stark.noCommonBound,
    ``Stark.commonBound,
    ``Stark.actualCoordinate,
    ``Stark.imageToCoefficients,
    ``Stark.recoveryOutside,
    ``Stark.nearOfAgreementOn,
    ``Stark.recoverProjectionOn,
    ``Stark.decodeWord_none_iff,
    ``Stark.nearUnique,
    ``Stark.decodeWord_some_iff,
    ``Stark.recoveredTraceIsCanonical,
    ``Stark.recoverCanonicalTrace,
    ``Stark.traceChallengeIndependent,
    ``Stark.scalarCount,
    ``Stark.scalarGood,
    ``Stark.foldCount,
    ``Stark.backward,
    ``Stark.protocolTwo,
    ``Stark.adaptiveCount,
    ``Stark.adaptiveFolds,
    ``Stark.cleanOnTape,
    ``Stark.adaptiveRecovery,
    ``Stark.intersectionBound,
    ``Stark.permutationIntersection,
    ``Stark.polynomialIdentity,
    ``Stark.rsDistance,
    ``Stark.uniqueDecoding,
    ``Stark.fiberProjection,
    ``Stark.shiftedAgreement,
    ``Stark.foldingSum,
    ``Stark.passingTuples,
    ``Stark.queryFraction,
    ``Stark.denominator,
    ``Stark.unmaskAt,
    ``Stark.maskMix,
    ``Stark.quotientIdentity,
    ``Stark.quotientDegree,
    ``Stark.rebuildDegree,
    ``Stark.atClaim,
    ``Stark.recoverOriginal,
    ``Stark.reconstructEval,
    ``Stark.evenEval,
    ``Stark.oddEval,
    ``Stark.foldEval,
    ``Stark.foldDegree,
    ``Stark.reconstructionDegree,
    ``Stark.recoverPair,
    ``Stark.signInvariant,
    ``Stark.squareFiber,
    ``Stark.squareSize,
    ``Stark.componentWords,
    ``Stark.cosetClosed,
    ``Stark.projectedDensity,
    ``Stark.recoverStep,
    ``Stark.maskCount,
    ``Stark.maskSize,
    ``Stark.maskRecovery,
    ``Stark.protocolThree,
    ``Stark.adaptiveDeep,
    ``Stark.siteZero,
    ``Stark.siteNext,
    ``Stark.sizeHalf,
    ``Stark.scheduleCost,
    ``Stark.sitesInside,
    ``Stark.localPass,
    ``Stark.siteDensity,
    ``Stark.siteBudget]
  let allowed := [``propext, ``Classical.choice, ``Quot.sound]
  for name in required do
    let some (.thmInfo _) := (← getEnv).find? name
      | throwError "Expected a theorem: {name}"
    let deps ← collectAxioms name
    for dep in deps do
      unless allowed.contains dep do
        throwError "{name} uses unapproved dependency {dep}"
    logInfo m!"Checked {name}: {deps}"
