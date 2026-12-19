# Makes the synthetic speech the tests use (Windows' own voice, so nothing private is committed).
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
$voice.Dispose()
