import { describe, expect, it } from 'vitest'
import { fadeOf, hexOf, insetsOf, layersOf, plateOf, stripesOf } from '@/web/woke/dock/native-card'

// What a dock card's page tells the native app of its grounds (dock/native-card.ts).
describe('grounds of a card', () => {
  it('splits layers at the outer commas only', () => {
    expect(layersOf('url("/images/a.png"), linear-gradient(90deg, rgba(1, 2, 3, 0.5), rgb(4, 5, 6) 40%)')).toEqual(['url("/images/a.png")', 'linear-gradient(90deg, rgba(1, 2, 3, 0.5), rgb(4, 5, 6) 40%)'])
    expect(layersOf('none')).toEqual(['none'])
  })
  it('reads a fade, with the places nobody gave', () => {
    expect(fadeOf('linear-gradient(90deg, rgb(0, 0, 0), rgb(255, 0, 0), rgb(255, 255, 255))')).toEqual({ down: false, stops: [[0, '#000000ff'], [0.5, '#ff0000ff'], [1, '#ffffffff']] })
    expect(fadeOf('linear-gradient(rgb(0, 0, 0) 25%, rgb(255, 0, 0))')).toEqual({ down: true, stops: [[0.25, '#000000ff'], [1, '#ff0000ff']] })
  })
  it('turns one that runs the other way', () => {
    expect(fadeOf('linear-gradient(to left, rgb(0, 0, 0) 20%, rgb(255, 0, 0))')).toEqual({ down: false, stops: [[0, '#ff0000ff'], [0.8, '#000000ff']] })
  })
  it('fades out in the colour it fades from', () => {
    expect(fadeOf('linear-gradient(90deg, rgba(0, 0, 0, 0), rgba(175, 96, 37, 0.6), rgba(0, 0, 0, 0))')?.stops.map(s => s[1])).toEqual(['#af602500', '#af602599', '#af602500'])
  })
  it('leaves out what it cannot draw', () => {
    expect(fadeOf('radial-gradient(rgb(0, 0, 0), rgb(1, 1, 1))')).toBeNull()
    expect(fadeOf('linear-gradient(90deg, rgba(0, 0, 0, 0), rgba(0, 0, 0, 0))')).toBeNull()
    expect(hexOf('rgba(0, 0, 0, 0)')).toBeNull()
  })
  it('keeps the sharp lines of a shadow, not its glow', () => {
    expect(insetsOf('rgb(212, 166, 74) 2px 0px 0px 0px inset')).toEqual([['#d4a64aff', 0, 0, 0, 2]])
    expect(insetsOf('rgb(0, 0, 0) 0px -1px 0px 0px inset, rgb(1, 1, 1) 0px 0px 0px 1px inset')).toEqual([['#010101ff', 1, 1, 1, 1], ['#000000ff', 0, 0, 1, 0]])
    expect(insetsOf('rgba(0, 0, 0, 0.5) 0px 0px 12px 0px inset, rgb(0, 0, 0) 0px 0px 0px 1px')).toEqual([])
  })
  it('draws upright stripes', () => {
    const svg = stripesOf('repeating-linear-gradient(90deg, rgb(1, 2, 3) 0px, rgb(1, 2, 3) 3px, rgba(0, 0, 0, 0) 3px, rgba(0, 0, 0, 0) 6px)', 8, 10)
    expect(svg).toContain('<path d="M0 0H3V10H0ZM6 0H8V10H6Z" fill="#010203" fill-opacity="1"/>')
    expect(stripesOf('repeating-linear-gradient(90deg, rgb(1, 2, 3) 0px, rgb(4, 5, 6) 3px)', 8, 10)).toBeNull()
    expect(stripesOf('linear-gradient(90deg, rgb(1, 2, 3), rgb(4, 5, 6))', 8, 10)).toBeNull()
  })
  it("reads the game's bars and buttons", () => {
    expect(plateOf('url("https://app.local/images/poe-ui/category.png")', '0 24 fill', '0px 22px')).toEqual({ src: '/images/poe-ui/category.png', slice: 24, end: 22 })
    expect(plateOf('none', '100%', '1')).toBeNull()
    expect(plateOf('url("/images/poe-ui/frame.png")', '44', '30px')).toBeNull()
  })
})
