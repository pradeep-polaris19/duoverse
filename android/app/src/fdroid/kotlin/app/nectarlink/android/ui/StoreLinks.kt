// SPDX-License-Identifier: GPL-3.0-or-later
package app.nectarlink.android.ui

/** The links that differ between builds ([Link]): the F-Droid build's, the same as the GitHub build's. */
internal object StoreLinks {
    const val DONATE = "https://duoverse.invalid/"
    const val REPO = "https://duoverse.invalid/"
    const val RELEASES = "https://duoverse.invalid/"
    /** A filed report's issue: this, then its number. */
    const val ISSUES = "https://duoverse.invalid/"
    /** Settings links the repository's privacy page from the guide instead. */
    const val PRIVACY = ""
    /** The hosts these point at. */
    val HOSTS: Set<String> = setOf("buymeacoffee.com", "github.com")
}
