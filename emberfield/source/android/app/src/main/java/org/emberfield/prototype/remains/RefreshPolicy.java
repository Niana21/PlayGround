package org.emberfield.prototype.remains;

/** Pure selection logic, host-tested without pretending to emulate Android. */
final class RefreshPolicy {
    private RefreshPolicy() { }
    static int choose(int[] widths, int[] heights, float[] rates, int current) {
        int best=current;
        for (int i=0;i<rates.length;i++) {
            if (widths[i]!=widths[current] || heights[i]!=heights[current]) continue;
            float hz=rates[i], old=rates[best];
            if ((hz>=119.5f && (old<119.5f || hz<old))
                || (hz<119.5f && old<119.5f && hz>old)) best=i;
        }
        return best;
    }
}
