package org.mathwright.android;

/** Named resource-limit profiles shared with the core engine. */
public enum LimitsProfile {
    /** Default limits for trusted local callers. */
    DEFAULT("default"),
    /** Reduced limits for formulas from models or external documents. */
    UNTRUSTED("untrusted"),
    /** Trusted editor profile with a larger cache and font budget. */
    EDITOR("editor");

    private final String wireName;

    LimitsProfile(String wireName) {
        this.wireName = wireName;
    }

    /** Returns the profile identifier accepted by the C ABI. */
    public String wireName() {
        return wireName;
    }
}
