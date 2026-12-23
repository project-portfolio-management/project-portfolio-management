package io.github.projectportfoliomanagement.mobile.api

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class AddressesTest {
    @Test fun developmentAddressesAreLoopbackAndTheEmulatorHost() {
        listOf("http://localhost:5150", "http://127.0.0.1", "http://127.1.2.3:80", "http://[::1]:5150", "http://10.0.2.2:5150")
            .forEach { assertTrue(it, Addresses.isDevelopment(it)) }
        listOf("http://10.0.2.3", "https://ppm.example.org", "http://localhost.example.org", "ftp://localhost", "nonsense")
            .forEach { assertFalse(it, Addresses.isDevelopment(it)) }
    }

    @Test fun httpsIsRequiredExceptForDevelopmentAddresses() {
        assertTrue(Addresses.isAllowed("https://ppm.example.org"))
        assertTrue(Addresses.isAllowed("http://10.0.2.2:5150"))
        assertFalse(Addresses.isAllowed("http://ppm.example.org"))
        assertFalse(Addresses.isAllowed("ppm.example.org"))
        assertFalse(Addresses.isAllowed(""))
    }

    // AU-147: the check and the request must read an address alike, or one that passes the check fails when it is used.
    @Test fun anAddressTheTransportCannotUseIsNotAllowed() {
        listOf(
            "https://ppm.example.org:99999", "https://ppm.example.org:0", "https://ppm.example.org:abc", "http://localhost:70000",
            "https://", "https:ppm.example.org", "https:/ppm.example.org", "https://ex ample.org", "https://[::1",
        ).forEach { assertFalse(it, Addresses.isAllowed(it)) }
        listOf("https://ppm.example.org:65535", "HTTPS://PPM.example.org", " https://my_host.example.org/ppm ", "http://[0:0:0:0:0:0:0:1]:80")
            .forEach { assertTrue(it, Addresses.isAllowed(it)) }
        assertFalse(Addresses.isDevelopment("http://localhost:70000"))
    }

    @Test fun normaliseDropsTheTrailingSlash() {
        assertEquals("https://a.example/x", Addresses.normalise(" https://a.example/x/ "))
    }
}
