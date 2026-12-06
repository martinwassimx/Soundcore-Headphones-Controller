package com.oppzippy.openscq30

import android.Manifest
import android.bluetooth.BluetoothAdapter
import android.bluetooth.BluetoothDevice
import android.bluetooth.BluetoothManager
import android.bluetooth.BluetoothSocket
import android.content.Context
import android.content.pm.PackageManager
import android.util.Log
import androidx.core.app.ActivityCompat
import com.oppzippy.openscq30.features.soundcoredevice.AndroidRfcommConnectionBackendImpl
import com.oppzippy.openscq30.lib.bindings.AndroidException
import com.oppzippy.openscq30.lib.bindings.ManualRfcommConnectionBox
import com.oppzippy.openscq30.lib.bindings.RfcommServiceSelectionStrategy
import com.oppzippy.openscq30.test.MainDispatcherRule
import io.mockk.clearAllMocks
import io.mockk.every
import io.mockk.junit4.MockKRule
import io.mockk.mockk
import io.mockk.mockkStatic
import io.mockk.verify
import java.io.IOException
import java.util.UUID
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.test.runTest
import org.junit.After
import org.junit.Assert
import org.junit.Rule
import org.junit.Test

class ConnectionBackends {
    @get:Rule
    val mockkRule = MockKRule(this)

    @get:Rule
    val mainDispatcherRule = MainDispatcherRule()

    @After
    fun tearDown() {
        clearAllMocks()
    }

    @Test
    fun testListDevices() = runTest {
        var i = 0
        while (testListDevicesUpToFailurePoint(this, i)) {
            i += 1
        }
    }

    /**
     * @return true if we have not yet reached the maximum value for maxIndex
     */
    suspend fun testListDevicesUpToFailurePoint(coroutineScope: CoroutineScope, maxIndex: Int): Boolean {
        println("running test $maxIndex")

        clearAllMocks()
        mockkStatic(Log::class)
        every { Log.d(any<String>(), any<String>()) } returns 1
        every { Log.i(any<String>(), any<String>()) } returns 1
        every { Log.e(any<String>(), any<String>()) } returns 1
        every { Log.w(any<String>(), any<String>()) } returns 1

        mockkStatic(ActivityCompat::class)
        mockkStatic(ActivityCompat::checkSelfPermission)

        val context: Context = mockk()
        val bluetoothManager: BluetoothManager = mockk()
        val adapter: BluetoothAdapter = mockk()

        val firstDevice = mockk<BluetoothDevice>()
        every { firstDevice.name } returns "First Device"
        every { firstDevice.address } returns "00:00:00:00:00:00"

        val secondDevice = mockk<BluetoothDevice>()
        every { secondDevice.name } returns "Second Device"
        every { secondDevice.address } returns "00:00:00:00:00:01"

        val bondedDevices = setOf(firstDevice, secondDevice)

        every { bluetoothManager.adapter } returns adapter

        val backend = AndroidRfcommConnectionBackendImpl(context, coroutineScope)
        val conditions = listOf(
            Condition(
                name = "null BluetoothManager",
                setSuccess = {
                    every { context.getSystemService(BluetoothManager::class.java) } returns bluetoothManager
                },
                setFailure = {
                    every { context.getSystemService(BluetoothManager::class.java) } returns null
                },
                assertFailureHandled = { verify(exactly = 1) { Log.e(any<String>(), any<String>()) } },
            ),
            Condition(
                name = "no permission",
                setSuccess = {
                    every {
                        ActivityCompat.checkSelfPermission(context, Manifest.permission.BLUETOOTH_CONNECT)
                    } returns PackageManager.PERMISSION_GRANTED
                    every {
                        ActivityCompat.checkSelfPermission(context, Manifest.permission.ACCESS_FINE_LOCATION)
                    } returns PackageManager.PERMISSION_GRANTED
                },
                setFailure = {
                    every {
                        ActivityCompat.checkSelfPermission(context, Manifest.permission.BLUETOOTH_CONNECT)
                    } returns PackageManager.PERMISSION_DENIED
                    every {
                        ActivityCompat.checkSelfPermission(context, Manifest.permission.ACCESS_FINE_LOCATION)
                    } returns PackageManager.PERMISSION_DENIED
                },
                assertFailureHandled = { verify(exactly = 1) { Log.e(any<String>(), any<String>()) } },
            ),
            Condition(
                name = "null bondedDevices",
                setSuccess = { every { adapter.bondedDevices } returns bondedDevices },
                setFailure = { every { adapter.bondedDevices } returns null },
                assertFailureHandled = { verify(exactly = 1) { Log.e(any<String>(), any<String>()) } },
            ),
            Condition(
                name = "null name on a device",
                setSuccess = {},
                setFailure = {
                    val firstDevice = bondedDevices.first()
                    every { firstDevice.name } returns null
                    every { context.getString(R.string.unknown) } returns "Unknown"
                },
                assertFailureHandled = {
                    verify(exactly = 1) { Log.w(any<String>(), any<String>()) }
                    verify(exactly = 1) { context.getString(R.string.unknown) }
                },
                expectedReturnSetSize = 2,
            ),
        )

        conditions.forEachIndexed { index, condition ->
            if (index < maxIndex) {
                println("setting ${condition.name} to success")
                condition.setSuccess()
            } else {
                condition.setFailure()
            }
        }

        val expectedReturnSetSize = conditions.getOrNull(maxIndex)?.expectedReturnSetSize ?: 2

        Assert.assertEquals(expectedReturnSetSize, backend.devices().size)

        return maxIndex <= conditions.size
    }

    @Test
    fun testConnectThrowsOnErrorAndClosesSocket() = runTest {
        mockkStatic(Log::class)
        every { Log.d(any<String>(), any<String>()) } returns 1
        every { Log.w(any<String>(), any<String>()) } returns 1
        every { Log.w(any<String>(), any<String>(), any()) } returns 1
        every { Log.e(any<String>(), any<String>()) } returns 1
        every { Log.e(any<String>(), any<String>(), any()) } returns 1

        mockkStatic(ActivityCompat::class)
        every { ActivityCompat.checkSelfPermission(any(), any()) } returns PackageManager.PERMISSION_GRANTED

        val context: Context = mockk()
        val backend = AndroidRfcommConnectionBackendImpl(context, this)
        val strategy = RfcommServiceSelectionStrategy.Constant(UUID.randomUUID())
        val box: ManualRfcommConnectionBox = mockk(relaxed = true)

        // 1. Null BluetoothManager
        every { context.getSystemService(BluetoothManager::class.java) } returns null
        Assert.assertThrows(AndroidException.Other::class.java) {
            kotlinx.coroutines.runBlocking { backend.connect("00:00:00:00:00:00", strategy, box) }
        }

        // 2. Null adapter
        val manager: BluetoothManager = mockk()
        every { context.getSystemService(BluetoothManager::class.java) } returns manager
        every { manager.adapter } returns null
        Assert.assertThrows(AndroidException.Other::class.java) {
            kotlinx.coroutines.runBlocking { backend.connect("00:00:00:00:00:00", strategy, box) }
        }

        // 3. Bluetooth disabled
        val adapter: BluetoothAdapter = mockk()
        every { manager.adapter } returns adapter
        every { adapter.isEnabled } returns false
        Assert.assertThrows(AndroidException.Other::class.java) {
            kotlinx.coroutines.runBlocking { backend.connect("00:00:00:00:00:00", strategy, box) }
        }

        // 4. Null bondedDevices
        every { adapter.isEnabled } returns true
        every { adapter.bondedDevices } returns null
        Assert.assertThrows(AndroidException.Other::class.java) {
            kotlinx.coroutines.runBlocking { backend.connect("00:00:00:00:00:00", strategy, box) }
        }

        // 5. Device not found
        every { adapter.bondedDevices } returns emptySet()
        Assert.assertThrows(AndroidException.Other::class.java) {
            kotlinx.coroutines.runBlocking { backend.connect("00:00:00:00:00:00", strategy, box) }
        }

        // 6. Missing UUIDs for Dynamic strategy
        val btDevice: BluetoothDevice = mockk()
        every { btDevice.address } returns "00:00:00:00:00:00"
        every { btDevice.uuids } returns null
        every { adapter.bondedDevices } returns setOf(btDevice)
        val dynamicStrategy = RfcommServiceSelectionStrategy.Dynamic(mockk(relaxed = true))
        Assert.assertThrows(AndroidException.Other::class.java) {
            kotlinx.coroutines.runBlocking { backend.connect("00:00:00:00:00:00", dynamicStrategy, box) }
        }

        // 7. Socket creation failure
        every { btDevice.createRfcommSocketToServiceRecord(any()) } throws IOException("create failed")
        Assert.assertThrows(AndroidException.Other::class.java) {
            kotlinx.coroutines.runBlocking { backend.connect("00:00:00:00:00:00", strategy, box) }
        }

        // 8. Socket connect IOException closes socket
        val socket: BluetoothSocket = mockk(relaxed = true)
        every { btDevice.createRfcommSocketToServiceRecord(any()) } returns socket
        every { socket.connect() } throws IOException("connect failed")
        Assert.assertThrows(AndroidException.Other::class.java) {
            kotlinx.coroutines.runBlocking { backend.connect("00:00:00:00:00:00", strategy, box) }
        }
        verify(exactly = 1) { socket.close() }

        // 9. CancellationException closes socket and rethrows
        val cancelSocket: BluetoothSocket = mockk(relaxed = true)
        every { btDevice.createRfcommSocketToServiceRecord(any()) } returns cancelSocket
        every { cancelSocket.connect() } throws CancellationException("cancelled")
        Assert.assertThrows(CancellationException::class.java) {
            kotlinx.coroutines.runBlocking { backend.connect("00:00:00:00:00:00", strategy, box) }
        }
        verify(exactly = 1) { cancelSocket.close() }
    }
}

data class Condition(
    val name: String,
    val setSuccess: () -> Unit,
    val setFailure: () -> Unit,
    val assertFailureHandled: () -> Unit,
    val expectedReturnSetSize: Int = 0,
)
