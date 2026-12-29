package com.supereyes.metadiary

import android.app.Activity
import android.content.Context
import android.graphics.Color
import android.os.Bundle
import android.text.Editable
import android.text.InputType
import android.text.SpannableString
import android.text.Spanned
import android.text.TextWatcher
import android.text.style.ForegroundColorSpan
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.Button
import android.widget.CalendarView
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import android.widget.Toast
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

class MainActivity : Activity() {

    companion object {
        init {
            System.loadLibrary("diary_core")
        }
    }

    private external fun extractNative(text: String, known: String): String

    private data class Row(
        val type: String,
        val person: String,
        val value: String,
        val value2: String,
        val unit: String,
        val context: String,
        val obj: String,
        val kind: String
    )

    private val prefs by lazy { getSharedPreferences("diary", Context.MODE_PRIVATE) }
    private var selectedDate: String = today()
    private val pending = mutableListOf<Row>()

    private lateinit var homeScreen: LinearLayout
    private lateinit var calendarScreen: LinearLayout
    private lateinit var mattersScreen: LinearLayout
    private lateinit var confirmScreen: LinearLayout
    private lateinit var diaryEdit: EditText
    private lateinit var dateLabel: TextView
    private lateinit var searchEdit: EditText
    private lateinit var searchResults: LinearLayout
    private lateinit var mattersList: LinearLayout
    private lateinit var confirmList: LinearLayout
    private lateinit var mattersButton: Button
    private lateinit var floatingPlus: Button

    private fun today(): String =
        SimpleDateFormat("yyyy-MM-dd", Locale.US).format(Date())

    private fun dp(v: Int): Int = (v * resources.displayMetrics.density).toInt()

    private fun typeName(type: String): String = when (type) {
        "glucose" -> "血糖"
        "blood_pressure" -> "血压"
        "weight" -> "体重"
        "temperature" -> "体温"
        "fuel" -> "加油"
        "watering" -> "浇水"
        else -> type
    }

    private fun label(text: String, size: Float = 16f): TextView {
        val tv = TextView(this)
        tv.text = text
        tv.textSize = size
        tv.setPadding(0, dp(6), 0, dp(6))
        return tv
    }

    private fun actionButton(text: String, onClick: () -> Unit): Button {
        val b = Button(this)
        b.text = text
        b.setOnClickListener { onClick() }
        return b
    }

    private fun screenLayout(): LinearLayout {
        val layout = LinearLayout(this)
        layout.orientation = LinearLayout.VERTICAL
        layout.setPadding(dp(16), dp(16), dp(16), dp(16))
        layout.layoutParams = FrameLayout.LayoutParams(
            ViewGroup.LayoutParams.MATCH_PARENT,
            ViewGroup.LayoutParams.MATCH_PARENT
        )
        return layout
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        val root = LinearLayout(this)
        root.orientation = LinearLayout.VERTICAL

        val content = FrameLayout(this)
        content.layoutParams = LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f
        )
        root.addView(content)

        homeScreen = buildHomeScreen()
        calendarScreen = buildCalendarScreen()
        mattersScreen = buildMattersScreen()
        confirmScreen = buildConfirmScreen()
        content.addView(homeScreen)
        content.addView(calendarScreen)
        content.addView(mattersScreen)
        content.addView(confirmScreen)

        floatingPlus = actionButton("+") {
            diaryEdit.requestFocus()
            diaryEdit.setSelection(diaryEdit.text.length)
        }
        floatingPlus.textSize = 24f
        val plusParams = FrameLayout.LayoutParams(dp(56), dp(56))
        plusParams.gravity = Gravity.BOTTOM or Gravity.END
        plusParams.setMargins(0, 0, dp(16), dp(16))
        floatingPlus.layoutParams = plusParams
        content.addView(floatingPlus)

        val bottomNav = LinearLayout(this)
        bottomNav.orientation = LinearLayout.HORIZONTAL
        val homeButton = actionButton("首页") { showScreen(homeScreen) }
        val calendarButton = actionButton("日历") { showScreen(calendarScreen) }
        mattersButton = actionButton("事项") { showScreen(mattersScreen) }
        for (b in listOf(homeButton, calendarButton, mattersButton)) {
            b.layoutParams = LinearLayout.LayoutParams(
                0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f
            )
            bottomNav.addView(b)
        }
        root.addView(bottomNav)

        setContentView(root)
        loadDiary()
        showScreen(homeScreen)
        updateMattersDot()
    }

    override fun onPause() {
        super.onPause()
        if (::diaryEdit.isInitialized) {
            prefs.edit()
                .putString("diary_" + selectedDate, diaryEdit.text.toString())
                .apply()
        }
    }

    private fun showScreen(screen: LinearLayout) {
        homeScreen.visibility = if (screen === homeScreen) View.VISIBLE else View.GONE
        calendarScreen.visibility = if (screen === calendarScreen) View.VISIBLE else View.GONE
        mattersScreen.visibility = if (screen === mattersScreen) View.VISIBLE else View.GONE
        confirmScreen.visibility = if (screen === confirmScreen) View.VISIBLE else View.GONE
        floatingPlus.visibility = if (screen === homeScreen) View.VISIBLE else View.GONE
        if (screen === mattersScreen) refreshMatters()
        if (screen === confirmScreen) refreshConfirm()
    }

    private fun buildHomeScreen(): LinearLayout {
        val layout = screenLayout()

        searchEdit = EditText(this)
        searchEdit.hint = "搜索事项"
        searchEdit.setSingleLine(true)
        layout.addView(searchEdit)

        searchResults = LinearLayout(this)
        searchResults.orientation = LinearLayout.VERTICAL
        layout.addView(searchResults)

        searchEdit.addTextChangedListener(object : TextWatcher {
            override fun beforeTextChanged(s: CharSequence?, start: Int, count: Int, after: Int) {}
            override fun onTextChanged(s: CharSequence?, start: Int, before: Int, count: Int) {}
            override fun afterTextChanged(s: Editable?) {
                refreshSearchResults(s?.toString()?.trim() ?: "")
            }
        })

        dateLabel = label("", 18f)
        layout.addView(dateLabel)

        diaryEdit = EditText(this)
        diaryEdit.hint = "今天发生了什么，照常写就行"
        diaryEdit.gravity = Gravity.TOP or Gravity.START
        diaryEdit.inputType = InputType.TYPE_CLASS_TEXT or
            InputType.TYPE_TEXT_FLAG_MULTI_LINE
        diaryEdit.layoutParams = LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f
        )
        layout.addView(diaryEdit)

        layout.addView(actionButton("保存并整理") { saveAndExtract() })
        return layout
    }

    private fun buildCalendarScreen(): LinearLayout {
        val layout = screenLayout()
        layout.addView(label("选一天，补记或改那天的日记", 16f))
        val calendar = CalendarView(this)
        calendar.setOnDateChangeListener { _, year, month, day ->
            selectedDate = String.format(Locale.US, "%04d-%02d-%02d", year, month + 1, day)
            loadDiary()
            showScreen(homeScreen)
        }
        layout.addView(calendar)
        return layout
    }

    private fun buildMattersScreen(): LinearLayout {
        val layout = screenLayout()
        layout.addView(label("事项", 20f))
        val scroll = ScrollView(this)
        mattersList = LinearLayout(this)
        mattersList.orientation = LinearLayout.VERTICAL
        scroll.addView(mattersList)
        layout.addView(scroll)
        return layout
    }

    private fun buildConfirmScreen(): LinearLayout {
        val layout = screenLayout()
        layout.addView(label("新事项确认", 20f))
        val scroll = ScrollView(this)
        confirmList = LinearLayout(this)
        confirmList.orientation = LinearLayout.VERTICAL
        scroll.addView(confirmList)
        layout.addView(scroll)
        return layout
    }

    private fun loadDiary() {
        dateLabel.text = if (selectedDate == today()) {
            selectedDate + "（今天）"
        } else {
            selectedDate
        }
        diaryEdit.setText(prefs.getString("diary_" + selectedDate, ""))
    }

    private fun knownEntries(): MutableSet<String> {
        val stored = prefs.getStringSet("known", emptySet()) ?: emptySet()
        return stored.toMutableSet()
    }

    private fun saveKnown(entries: Set<String>) {
        prefs.edit().putStringSet("known", entries).apply()
    }

    private fun saveAndExtract() {
        val text = diaryEdit.text.toString()
        prefs.edit().putString("diary_" + selectedDate, text).apply()

        val knownParam = knownEntries()
            .map { it.replace("|", ":") }
            .sorted()
            .joinToString(";")
        val result = extractNative(text, knownParam)

        val rows = result.split("\n")
            .filter { it.isNotBlank() }
            .map { line ->
                val f = line.split("|")
                Row(
                    type = f.getOrElse(0) { "" },
                    person = f.getOrElse(1) { "" },
                    value = f.getOrElse(2) { "" },
                    value2 = f.getOrElse(3) { "" },
                    unit = f.getOrElse(4) { "" },
                    context = f.getOrElse(5) { "" },
                    obj = f.getOrElse(6) { "" },
                    kind = f.getOrElse(7) { "" }
                )
            }

        val silentCount = rows.count { it.kind == "SilentRecord" }
        pending.clear()
        pending.addAll(rows.filter { it.kind != "SilentRecord" })
        updateMattersDot()

        if (pending.isEmpty()) {
            val msg = if (silentCount > 0) {
                "已保存，静默归档 " + silentCount + " 条"
            } else {
                "已保存"
            }
            Toast.makeText(this, msg, Toast.LENGTH_SHORT).show()
        } else {
            showScreen(confirmScreen)
        }
    }

    private fun describe(row: Row): String {
        val name = typeName(row.type)
        val valueText = when {
            row.value.isNotEmpty() && row.value2.isNotEmpty() ->
                row.value + "/" + row.value2 + row.unit
            row.value.isNotEmpty() -> row.value + row.unit
            else -> ""
        }
        return if (row.kind == "AmbiguousPerson") {
            listOf("这是谁的" + name + "？", valueText, row.context)
                .filter { it.isNotEmpty() }
                .joinToString(" ")
        } else {
            val who = if (row.person.isNotEmpty() && row.person != "我") row.person else ""
            listOf(who + name, valueText, row.context, row.obj)
                .filter { it.isNotEmpty() }
                .joinToString(" ")
        }
    }

    private fun refreshConfirm() {
        confirmList.removeAllViews()
        if (pending.isEmpty()) {
            confirmList.addView(label("没有需要确认的新事项"))
            confirmList.addView(actionButton("返回首页") { showScreen(homeScreen) })
            return
        }
        for (row in pending.toList()) {
            confirmList.addView(label(describe(row), 18f))
            val buttons = LinearLayout(this)
            buttons.orientation = LinearLayout.HORIZONTAL
            if (row.kind == "AmbiguousPerson") {
                val candidates = knownEntries()
                    .map { it.split("|") }
                    .filter { it.size == 2 && it[1] == row.type }
                    .map { it[0] }
                    .sorted()
                for (person in candidates) {
                    buttons.addView(actionButton(person + "的") {
                        pending.remove(row)
                        updateMattersDot()
                        refreshConfirm()
                    })
                }
            } else {
                buttons.addView(actionButton("确认") {
                    val entries = knownEntries()
                    entries.add(row.person + "|" + row.type)
                    saveKnown(entries)
                    pending.remove(row)
                    updateMattersDot()
                    refreshConfirm()
                })
            }
            buttons.addView(actionButton("忽略") {
                pending.remove(row)
                updateMattersDot()
                refreshConfirm()
            })
            confirmList.addView(buttons)
        }
    }

    private fun refreshMatters() {
        mattersList.removeAllViews()
        val entries = knownEntries().sorted()
        if (entries.isEmpty()) {
            mattersList.addView(label("还没有确认过的事项。写日记保存后，系统会提议新事项。"))
            return
        }
        for (entry in entries) {
            val parts = entry.split("|")
            if (parts.size != 2) continue
            val rowLayout = LinearLayout(this)
            rowLayout.orientation = LinearLayout.HORIZONTAL
            rowLayout.gravity = Gravity.CENTER_VERTICAL
            val nameView = label(parts[0] + " · " + typeName(parts[1]), 18f)
            nameView.layoutParams = LinearLayout.LayoutParams(0,
                ViewGroup.LayoutParams.WRAP_CONTENT, 1f)
            rowLayout.addView(nameView)
            rowLayout.addView(actionButton("归档") {
                val updated = knownEntries()
                updated.remove(entry)
                saveKnown(updated)
                refreshMatters()
                Toast.makeText(this, "已归档", Toast.LENGTH_SHORT).show()
            })
            mattersList.addView(rowLayout)
        }
    }

    private fun refreshSearchResults(query: String) {
        searchResults.removeAllViews()
        if (query.isEmpty()) return
        val matches = knownEntries().sorted().filter { entry ->
            val parts = entry.split("|")
            parts.size == 2 &&
                (parts[0].contains(query) || typeName(parts[1]).contains(query))
        }
        for (entry in matches) {
            val parts = entry.split("|")
            val display = parts[0] + " · " + typeName(parts[1])
            searchResults.addView(actionButton(display) {
                val prefix = if (parts[0] == "我") {
                    typeName(parts[1])
                } else {
                    parts[0] + typeName(parts[1])
                }
                val current = diaryEdit.text.toString()
                val separator = if (current.isEmpty() || current.endsWith("\n")) "" else "\n"
                diaryEdit.setText(current + separator + prefix)
                diaryEdit.requestFocus()
                diaryEdit.setSelection(diaryEdit.text.length)
                searchEdit.setText("")
            })
        }
    }

    private fun updateMattersDot() {
        if (!::mattersButton.isInitialized) return
        if (pending.isEmpty()) {
            mattersButton.text = "事项"
        } else {
            val text = "事项 ●"
            val span = SpannableString(text)
            span.setSpan(
                ForegroundColorSpan(Color.RED),
                text.length - 1,
                text.length,
                Spanned.SPAN_EXCLUSIVE_EXCLUSIVE
            )
            mattersButton.text = span
        }
    }
}
