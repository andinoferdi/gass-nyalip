type State = { speed: number; gas: boolean; slide: number; warning: number; near: number; side: number; crash: boolean; paused: boolean }
type Cue = 'pass'|'crash'|'land'|'start'|'win'|'gravel'|'lose'|'tap'
type Layer = { source: AudioBufferSourceNode | OscillatorNode; gain: GainNode; filter: BiquadFilterNode; pan?: StereoPannerNode }
const clamp = (n: number, min = 0, max = 1) => Math.max(min, Math.min(max, n))

export class MotorAudio {
  private context?: AudioContext
  private output?: GainNode
  private mix?: DynamicsCompressorNode
  private noise?: AudioBuffer
  private layers: Layer[] = []
  private voices = new Set<AudioScheduledSourceNode>()
  private volume = 0.75
  private paused = false
  private disposed = false
  private gear = 1
  private shiftTime = -Infinity
  private lastNear = 0
  private passingRate = 0

  start(): void {
    if (this.disposed || typeof window === 'undefined') return
    try {
      if (!this.context) this.init()
      if (this.context && this.context.state !== 'running') void this.context.resume().catch(() => {})
    } catch {
      this.release()
    }
  }

  private init(): void {
    const Audio = window.AudioContext ?? (window as Window & { webkitAudioContext?: typeof AudioContext }).webkitAudioContext
    if (!Audio) return
    const ctx = this.context = new Audio()
    this.mix = ctx.createDynamicsCompressor()
    this.mix.threshold.value = -16
    this.mix.knee.value = 22
    this.mix.ratio.value = 4
    this.mix.attack.value = 0.008
    this.mix.release.value = 0.17
    this.output = ctx.createGain()
    this.output.gain.value = this.paused ? 0 : this.volume * 0.65
    this.mix.connect(this.output).connect(ctx.destination)
    this.noise = ctx.createBuffer(1, ctx.sampleRate * 3, ctx.sampleRate)
    const samples = this.noise.getChannelData(0)
    for (let i = 0; i < samples.length; i++) samples[i] = Math.random() * 2 - 1
    const motor = ctx.createOscillator()
    motor.setPeriodicWave(ctx.createPeriodicWave(new Float32Array(9), new Float32Array([0,1,0.42,0.18,0.32,0.08,0.12,0.03,0.04])))
    motor.frequency.value = 65
    this.layer(motor, 'lowpass', 520, 0)
    this.oscillator('triangle', 33, 180, -0.13)
    this.texture('lowpass', 490, -0.3)
    this.texture('bandpass', 820, 0.32)
    this.texture('bandpass', 1390, 0)
    this.texture('bandpass', 630, -0.15)
    this.oscillator('sine', 58, 210, 0)
    this.oscillator('triangle', 100, 580, 0)
  }

  private connect(gain: GainNode, side: number): StereoPannerNode | undefined {
    if (typeof this.context!.createStereoPanner === 'function') {
      const pan = this.context!.createStereoPanner()
      pan.pan.value = side
      gain.connect(pan).connect(this.mix!)
      return pan
    }
    gain.connect(this.mix!)
  }

  private layer(source: Layer['source'], type: BiquadFilterType, frequency: number, side: number): void {
    const filter = this.context!.createBiquadFilter()
    filter.type = type
    filter.frequency.value = frequency
    filter.Q.value = type === 'bandpass' ? 0.9 : 0.7
    const gain = this.context!.createGain()
    gain.gain.value = 0
    source.connect(filter).connect(gain)
    const pan = this.connect(gain, side)
    this.layers.push({ source, filter, gain, pan })
    if ('buffer' in source) source.start(0, Math.random() * 2.7)
    else source.start()
  }

  private oscillator(type: OscillatorType, frequency: number, cutoff: number, side: number): void {
    const osc = this.context!.createOscillator()
    osc.type = type
    osc.frequency.value = frequency
    this.layer(osc, 'lowpass', cutoff, side)
  }

  private texture(type: BiquadFilterType, frequency: number, side: number): void {
    const source = this.context!.createBufferSource()
    source.buffer = this.noise!
    source.loop = true
    this.layer(source, type, frequency, side)
  }

  private smooth(param: AudioParam, value: number, time = 0.085): void {
    param.setTargetAtTime(value, this.context!.currentTime, time)
  }

  setVolume(value: number): void {
    this.volume = Number.isFinite(value) ? clamp(value) : 0
    if (this.output && this.context) this.smooth(this.output.gain, this.volume * (this.paused ? 0 : 0.65), 0.055)
  }

  update(data: State): void {
    if (this.paused !== data.paused) {
      this.paused = data.paused
      this.setVolume(this.volume)
      this.lastNear = 0
      this.passingRate = 0
    }
    if (this.context?.state !== 'running' || data.paused || this.layers.length !== 8) return
    const [motor, exhaust, road, wind, tyres, scrape, warning, traffic] = this.layers
    const speed = clamp(data.speed, 0, 48)
    const pace = clamp(speed / 40)
    const slide = clamp(Math.abs(data.slide))
    const load = data.gas && !data.crash ? 1 : 0.23
    const now = this.context.currentTime
    // Hysteresis avoids repeatedly shifting at the same road speed.
    const limits = [0, 16, 24, 32, 41, 50]
    const previousGear = this.gear
    if (this.gear < 5 && speed > limits[this.gear]) this.gear++
    else if (this.gear > 1 && speed < limits[this.gear - 1] - 2.5) this.gear--
    if (this.gear !== previousGear) {
      this.shiftTime = now
      if (speed > 10 && data.gas) this.burst(0.12, 450, 0.035)
    }
    const rpm = clamp((speed - limits[this.gear - 1]) / (limits[this.gear] - limits[this.gear - 1]))
    const dip = 1 - 0.45 * Math.exp(-Math.max(0, now - this.shiftTime) / 0.075)
    const pulse = (39 + rpm * 69 + speed * 0.32) * (0.85 + load * 0.15)
    this.smooth((motor.source as OscillatorNode).frequency, pulse, 0.07)
    this.smooth((exhaust.source as OscillatorNode).frequency, pulse * 0.5)
    this.smooth(motor.filter.frequency, 360 + load * 480 + rpm * 280)
    this.smooth(motor.gain.gain, (0.075 + load * 0.115) * dip * (data.crash ? 0.44 : 1))
    this.smooth(exhaust.gain.gain, (0.022 + load * 0.07) * dip)
    this.smooth(road.gain.gain, pace * 0.21)
    this.smooth(road.filter.frequency, 230 + speed * 19)
    this.smooth(wind.gain.gain, Math.pow(pace, 1.7) * 0.19)
    this.smooth(wind.filter.frequency, 350 + speed * 23)
    this.smooth(tyres.gain.gain, Math.pow(slide, 1.35) * pace * 0.28)
    this.smooth(tyres.filter.frequency, 900 + slide * 690)
    this.smooth(scrape.gain.gain, data.crash ? 0.2 + pace * 0.16 : 0)
    this.smooth(warning.gain.gain, clamp(data.warning) * 0.042)
    this.smooth((warning.source as OscillatorNode).frequency, 58 + 16 * clamp(data.warning))
    const near = clamp(data.near)
    this.passingRate = this.passingRate * 0.82 + (near - this.lastNear) * 0.18
    this.lastNear = near
    const doppler = clamp(1 + this.passingRate * 22, 0.66, 1.45)
    this.smooth((traffic.source as OscillatorNode).frequency, (84 + speed * 0.7) * doppler)
    this.smooth(traffic.gain.gain, Math.pow(near, 1.5) * 0.09)
    if (traffic.pan) this.smooth(traffic.pan.pan, clamp(data.side, -1, 1) * 0.88)
    if (tyres.pan) this.smooth(tyres.pan.pan, clamp(data.side, -1, 1) * 0.33)
  }

  private voice(source: Layer['source'], duration: number, frequency: number, endFrequency: number, volume: number, side: number, type: BiquadFilterType): void {
    const ctx = this.context!
    const now = ctx.currentTime
    const gain = ctx.createGain()
    const filter = ctx.createBiquadFilter()
    filter.type = type
    filter.frequency.value = frequency
    filter.frequency.exponentialRampToValueAtTime(endFrequency, now + duration)
    filter.Q.value = 0.9
    gain.gain.setValueAtTime(0.0001, now)
    gain.gain.exponentialRampToValueAtTime(Math.max(volume, 0.0001), now + 0.012)
    gain.gain.exponentialRampToValueAtTime(0.0001, now + duration)
    source.connect(filter).connect(gain)
    const pan = this.connect(gain, side)
    this.voices.add(source)
    source.onended = () => {
      source.disconnect()
      filter.disconnect()
      gain.disconnect()
      pan?.disconnect()
      this.voices.delete(source)
    }
    if ('buffer' in source) source.start(now, Math.random() * (3 - duration))
    else source.start(now)
    source.stop(now + duration + 0.006)
  }

  private burst(duration: number, frequency: number, level: number, side = 0, end = frequency, type: BiquadFilterType = 'bandpass'): void {
    if (this.voices.size >= 24) return
    const source = this.context!.createBufferSource()
    source.buffer = this.noise!
    this.voice(source, duration, frequency, end, level, side, type)
  }

  private tone(from: number, to: number, duration: number, level: number, side = 0, type: OscillatorType = 'sine'): void {
    if (this.voices.size >= 24) return
    const ctx = this.context!
    const source = ctx.createOscillator()
    source.type = type
    source.frequency.value = from
    source.frequency.exponentialRampToValueAtTime(to, ctx.currentTime + duration)
    this.voice(source, duration, Math.min(1300, from * 4), Math.min(1300, from * 4), level, side, 'lowpass')
  }

  hit(kind: Cue, strength = 1): void {
    if (this.context?.state !== 'running' || this.paused || !this.noise) return
    const a = 0.35 + clamp(strength) * 0.65
    const side = (Math.random() - 0.5) * 0.58
    switch (kind) {
      case 'pass':
        this.burst(0.42, 950, 0.2 * a, side, 380)
        this.tone(148, 76, 0.28, 0.07 * a, side, 'triangle')
        break
      case 'crash':
        this.tone(86, 31, 0.38, 0.48 * a)
        this.burst(0.37, 400, 0.44 * a, -side, 170, 'lowpass')
        this.burst(0.23, 1250, 0.33 * a, side, 470)
        this.burst(0.12, 3100, 0.15 * a, -side, 1540)
        break
      case 'land':
        this.tone(75, 35, 0.23, 0.28 * a)
        this.burst(0.18, 320, 0.23 * a, side, 320, 'lowpass')
        break
      case 'gravel':
        this.burst(0.15, 1050, 0.15 * a, side, 680)
        this.burst(0.06, 340, 0.11 * a, -side)
        break
      case 'tap':
        this.tone(110, 60, 0.09, 0.1 * a, side)
        this.burst(0.09, 520, 0.12 * a, side)
        break
      case 'start':
        this.tone(392, 415, 0.16, 0.16 * a, 0, 'triangle')
        break
      case 'win':
        this.tone(392, 587, 0.33, 0.13 * a, -0.2, 'triangle')
        this.tone(523, 784, 0.44, 0.12 * a, 0.2, 'triangle')
        break
      case 'lose':
        this.tone(162, 77, 0.5, 0.13 * a, 0, 'triangle')
        break
    }
  }

  private release(): void {
    for (const layer of this.layers) {
      try { layer.source.stop() } catch { /* Already stopped. */ }
      layer.source.disconnect()
      layer.filter.disconnect()
      layer.gain.disconnect()
      layer.pan?.disconnect()
    }
    for (const voice of this.voices) {
      try { voice.stop() } catch { /* Already stopped. */ }
      voice.disconnect()
    }
    this.layers = []
    this.voices.clear()
    this.output?.disconnect()
    this.mix?.disconnect()
    if (this.context && this.context.state !== 'closed') void this.context.close().catch(() => {})
    this.context = undefined
  }

  dispose(): void {
    if (this.disposed) return
    this.disposed = true
    this.release()
  }
}
