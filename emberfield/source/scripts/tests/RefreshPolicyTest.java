package org.emberfield.prototype.remains;
public final class RefreshPolicyTest {
    static void check(float[] rates, int current, int want) {
        int[] widths=new int[rates.length],heights=new int[rates.length];
        java.util.Arrays.fill(widths,1080);java.util.Arrays.fill(heights,2400);
        if (RefreshPolicy.choose(widths,heights,rates,current)!=want) throw new AssertionError(java.util.Arrays.toString(rates));
    }
    public static void main(String[] args) {
        check(new float[]{60},0,0);
        check(new float[]{60,90},0,1);
        check(new float[]{60,90,120},0,2);
        check(new float[]{60,144,120},0,2);
        check(new float[]{144,120,60},0,1);
        check(new float[]{60,144},0,1);
        check(new float[]{60,119.88f,144},0,1);
        check(new float[]{60,240,144},0,2);
        if (RefreshPolicy.choose(new int[]{1080,720,1080},new int[]{2400,1600,2400},new float[]{60,120,90},0)!=2) throw new AssertionError("resolution switch");
        System.out.println("PASS 9 refresh-mode selection cases; pure Java only, NOT Android lifecycle/device validation");
    }
}
