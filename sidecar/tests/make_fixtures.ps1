# Makes the spoken test clips with Windows' own voice. They are not committed: npm test runs this when they are missing.
Add-Type -AssemblyName System.Speech
$out = Join-Path $PSScriptRoot "fixtures"
$fmt = New-Object System.Speech.AudioFormat.SpeechAudioFormatInfo(16000, [System.Speech.AudioFormat.AudioBitsPerSample]::Sixteen, [System.Speech.AudioFormat.AudioChannel]::Mono)
$voice = New-Object System.Speech.Synthesis.SpeechSynthesizer
$voice.SelectVoice("Microsoft Zira Desktop")
$voice.SetOutputToWaveFile((Join-Path $out "english.wav"), $fmt)
$p = New-Object System.Speech.Synthesis.PromptBuilder
$p.AppendText("Today we make coffee with fresh water.")
$p.AppendBreak([TimeSpan]::FromSeconds(4))
$p.AppendText("Then we pour it slowly.")
$voice.Speak($p)
$voice.SetOutputToWaveFile((Join-Path $out "names.wav"), $fmt)
$p = New-Object System.Speech.Synthesis.PromptBuilder
$p.AppendText("Good morning, and welcome back to the kitchen.")
$p.AppendBreak([TimeSpan]::FromSeconds(3))
$p.AppendText("Today the beans were roasted by my friend Rozali.")
$p.AppendBreak([TimeSpan]::FromSeconds(2))
$p.AppendText("Thank you for watching, this is Zuhdi.")
$voice.Speak($p)
# One second each: a single word, and nothing at all.
$voice.SetOutputToWaveFile((Join-Path $out "one-word.wav"), $fmt)
$p = New-Object System.Speech.Synthesis.PromptBuilder
$p.AppendText("Coffee.")
$voice.Rate = 4  # fast enough to fit in a second
$voice.Speak($p)
$voice.Rate = 0
$voice.SetOutputToWaveFile((Join-Path $out "short-silence.wav"), $fmt)
$p = New-Object System.Speech.Synthesis.PromptBuilder
$p.AppendBreak([TimeSpan]::FromSeconds(1))
$voice.Speak($p)
# Where the voice starts each word, saved beside the clip: the tests' reference for timing.
$script:spoken = New-Object System.Collections.ArrayList
$voice.add_SpeakProgress({ param($s, $e) [void]$script:spoken.Add([ordered]@{ text = $e.Text; start = [math]::Round($e.AudioPosition.TotalSeconds, 3) }) })
function Save-Spoken($name) {
    ConvertTo-Json -InputObject @($script:spoken) | Set-Content -Encoding ascii (Join-Path $out "$name.json")
    $script:spoken.Clear()
}
# A minute of silence between two sentences.
$voice.SetOutputToWaveFile((Join-Path $out "long-silence.wav"), $fmt)
$p = New-Object System.Speech.Synthesis.PromptBuilder
$p.AppendText("Today we make coffee with fresh water.")
$p.AppendBreak([TimeSpan]::FromSeconds(60))
$p.AppendText("Then we pour it slowly into the cup.")
$voice.Speak($p)
Save-Spoken "long-silence"
# Fast talking.
$voice.SetOutputToWaveFile((Join-Path $out "fast.wav"), $fmt)
$p = New-Object System.Speech.Synthesis.PromptBuilder
$p.AppendText("First we grind the beans, then we heat the water, then we wait a moment, and then we pour the water slowly over the coffee until the cup is full and the kitchen smells good.")
$voice.Rate = 6
$voice.Speak($p)
$voice.Rate = 0
Save-Spoken "fast"
$voice.Dispose()
