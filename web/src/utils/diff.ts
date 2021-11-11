export interface WordDiffOp {
  kind: "equal" | "insert" | "delete" | "replace";
  text: string;
  previous?: string;
}

/**
 * Computes deterministic word-level LCS diff between an original hypothesis and an edited string.
 */
export function computeClientWordDiff(original: string, edited: string): WordDiffOp[] {
  const a = original.trim() ? original.trim().split(/\s+/) : [];
  const b = edited.trim() ? edited.trim().split(/\s+/) : [];
  const n = a.length;
  const m = b.length;

  const dp: number[][] = Array.from({ length: n + 1 }, () => Array(m + 1).fill(0));
  for (let i = 1; i <= n; i++) {
    for (let j = 1; j <= m; j++) {
      dp[i][j] =
        a[i - 1] === b[j - 1]
          ? dp[i - 1][j - 1] + 1
          : Math.max(dp[i - 1][j], dp[i][j - 1]);
    }
  }

  const ops: WordDiffOp[] = [];
  let i = n;
  let j = m;
  while (i > 0 || j > 0) {
    if (i > 0 && j > 0 && a[i - 1] === b[j - 1]) {
      ops.push({ kind: "equal", text: b[j - 1] });
      i--;
      j--;
    } else if (j > 0 && (i === 0 || dp[i][j - 1] >= dp[i - 1][j])) {
      ops.push({ kind: "insert", text: b[j - 1] });
      j--;
    } else {
      ops.push({ kind: "delete", text: a[i - 1] });
      i--;
    }
  }
  return ops.reverse();
}
