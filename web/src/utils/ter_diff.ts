export interface TerDiffOp {
  kind: "match" | "sub" | "ins" | "del";
  hypToken?: string;
  refToken?: string;
}

/**
 * Computes client-side word-level edit alignment (match / substitution / insertion / deletion)
 * for immediate interactive post-edit diagnostics.
 */
export function computeClientTerOps(hypothesis: string, reference: string): {
  ter: number;
  ops: TerDiffOp[];
} {
  const hyp = hypothesis.trim().split(/\s+/).filter(Boolean);
  const ref = reference.trim().split(/\s+/).filter(Boolean);
  const m = hyp.length;
  const n = ref.length;

  const dp: number[][] = Array.from({ length: m + 1 }, () => Array(n + 1).fill(0));
  for (let i = 0; i <= m; i++) dp[i][0] = i;
  for (let j = 0; j <= n; j++) dp[0][j] = j;

  for (let i = 1; i <= m; i++) {
    for (let j = 1; j <= n; j++) {
      const c = hyp[i - 1] === ref[j - 1] ? 0 : 1;
      dp[i][j] = Math.min(dp[i - 1][j - 1] + c, dp[i - 1][j] + 1, dp[i][j - 1] + 1);
    }
  }

  const ops: TerDiffOp[] = [];
  let i = m;
  let j = n;
  while (i > 0 || j > 0) {
    if (i > 0 && j > 0 && hyp[i - 1] === ref[j - 1] && dp[i][j] === dp[i - 1][j - 1]) {
      ops.push({ kind: "match", hypToken: hyp[i - 1], refToken: ref[j - 1] });
      i--;
      j--;
    } else if (i > 0 && j > 0 && dp[i][j] === dp[i - 1][j - 1] + 1) {
      ops.push({ kind: "sub", hypToken: hyp[i - 1], refToken: ref[j - 1] });
      i--;
      j--;
    } else if (i > 0 && dp[i][j] === dp[i - 1][j] + 1) {
      ops.push({ kind: "ins", hypToken: hyp[i - 1] });
      i--;
    } else {
      ops.push({ kind: "del", refToken: ref[j - 1] });
      j--;
    }
  }
  ops.reverse();
  const edits = dp[m][n];
  return { ter: edits / Math.max(1, n), ops };
}
