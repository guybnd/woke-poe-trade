<template>
  <div v-if="!error" class="layout-column min-h-0" :class="{ 'w-pc-results-stale': dim }" style="height: auto;">
    <!-- woke: in the Search row, while the results are filtered here. -->
    <teleport v-if="statusSlot && stale && list && narrow" :to="statusSlot">
      <span class="w-pc-status w-pc-status-local"
        :title="`Filtered from the ${loadedCount} listings already loaded, without a new search. They're still the cheapest that fit; the search found ${list.total}.`">
        <!-- The full line where the row has room, "14/20" where it doesn't, nothing where even that won't fit
             (the table's foot says it too). The title has it all. -->
        <span class="w-pc-status-full"><span class="w-pc-status-note">Matched</span> <b>{{ fitCount }} of {{ loadedCount }} here</b></span>
        <b class="w-pc-status-short">{{ fitCount }}/{{ loadedCount }}</b>
      </span>
    </teleport>
    <div v-if="item.info.exchangeable" :class="$style.legacyMessage">
      {{ t(':legacy_bulk_xchg_msg') }}
    </div>
    <div v-show="!stale" class="w-pc-toolbar mb-2 flex pl-2">
      <!-- woke: the count, said once: shown / found. The foot keeps only why rows are hidden. -->
      <span class="w-pc-matched w-pc-count mr-2" data-listing-count
        :data-found="list ? `${list.total}${list.inexact ? '+' : ''}` : undefined"
        :data-shown="list ? shownCount : undefined"
        :data-settled="list && listSettled ? '' : undefined"
        :title="countTitle">
        <span v-if="!list" class="w-pc-count-wait">&hellip;</span>
        <template v-else><b>{{ list.total > shownCount ? shownCount : list.total }}{{ list.total > shownCount || !list.inexact ? '' : '+' }}</b><span v-if="list.total > shownCount" class="w-pc-count-of">/ {{ list.total }}{{ list.inexact ? '+' : '' }}</span></template>
      </span>
      <online-filter class="w-pc-online" :class="{ invisible: !list }" :filters="filters" api="trade" />
      <button type="button" class="w-pc-bulk" :class="{ invisible: !list, on: bulk }" :aria-pressed="bulk"
        :title="bulkTitle" @click="toggleBulk">Bulk<span v-if="bulkNote" class="ml-1">{{ bulkNote }}</span></button>
      <!-- woke: which currency the listings ask for: both coins (All), Chaos, Divine. Filters what's loaded,
           never searches. Coins only, as the bar has little room; the coin box keeps one width. -->
      <button v-if="currencyChoice" type="button" class="w-pc-bulk w-pc-currency" data-currency-chip
        :class="{ invisible: !list, on: currency !== 'all' }" :data-step="currency"
        :title="currencyTitle" :aria-label="`Listing currency: ${currencyLabel}`"
        :aria-pressed="currency !== 'all'" @click="stepCurrency">
        <span class="w-pc-currency-coins" :class="{ three: chipCoins.length > 2 }">
          <img v-for="coin of chipCoins" :key="coin" :src="coinFor(coin)" alt=""
            :class="{ shown: currency === 'all' || currency === coin }">
        </span>
<span v-if="currencyNote" class="ml-1">{{ currencyNote }}</span>
      </button>
      <!-- woke: the search found more than the 100 it handed back: search again from the
           top price loaded, adding those listings. -->
      <button v-if="canPricier || pricierNote" type="button" class="w-pc-bulk ml-1" data-pricier :disabled="fetching || !canPricier"
        :title="pricierTitle" @click="pricier">Pricier<span v-if="pricierNote" class="ml-1">{{ pricierNote }}</span></button>
      <!-- woke: a beast's listings with the Blood Altar keep mod only, from what's loaded (no search can ask for it). -->
      <button v-if="isBeast" type="button" class="w-pc-bulk ml-1" data-keep-only
        :class="{ invisible: !list, on: keepOnly }" :aria-pressed="keepOnly"
        title="Show only the loaded listings with a chance not to be consumed at the Blood Altar. The trade site can't search for this mod, so this filters the listings already loaded."
        @click="toggleKeepOnly"><i class="fas fa-recycle mr-1" />Keep only</button>
      <!-- woke: the price check's own chips beside Bulk (a map's Exchange). -->
      <slot name="chips" />
      <div class="w-pc-grow flex-1"></div>
      <!-- woke: the price check's prefix / suffix caps, editing its live filters. -->
      <slot name="toolbar" />
      <button type="button" class="w-icon-btn mr-1" :class="{ invisible: !list }" title="Search again: results are otherwise kept for 5 minutes"
        :disabled="fetching" @click="refresh"><i class="fas fa-sync-alt text-xs" /><span v-if="refreshNote" class="text-xs ml-1">{{ refreshNote }}</span></button>
      <trade-links :class="{ invisible: !list }"
        :get-link="makeTradeLink" :suggest-name="suggestName" />
    </div>
    <!-- woke: the trade site asked for a wait. The listings stay as they are, usable ("dont dim the
         listings i may still want to interact with them"); at 0 it searches once by itself. -->
    <div v-if="limitWait" class="w-pc-wait mb-2" role="status" data-trade-wait
      title="The trade site asked Woke to slow down. Searching again sooner makes the wait longer, so Woke searches again by itself when this reaches 0.">
      <div class="w-pc-wait-line">
        <i class="fas fa-hourglass-half w-pc-wait-icon" />
        <span class="w-pc-wait-label">Trade site wait</span>
        <b class="w-pc-wait-clock">{{ waitClock }}</b>
        <span v-if="limitOld" class="w-pc-wait-old" title="These listings are from your last search of this item. The new search runs when the wait ends.">last search</span>
        <span class="grow" />
        <button type="button" class="w-pc-bulk" @click="openTradeLink">{{ t('Browser') }}</button>
      </div>
      <span class="w-pc-wait-drain"><i :style="{ width: waitLeft }" /></span>
      <AllowanceWhy />
    </div>
    <no-answer v-else-if="noAnswer && !tableLoading" :old="limitOld" @again="tryAgain">
      <button type="button" class="w-pc-bulk" @click="openTradeLink">{{ t('Browser') }}</button>
    </no-answer>
    <slow-answer v-else :asked="unanswered" :again="again" />
    <teleport v-if="verdictSlot" :to="verdictSlot">
      <!-- poe.ninja's mark (on the name line) and its chart; no price row. -->
      <price-verdict
        :item="item"
        :insight="verdictInsight"
        :divine="divine"
        :log-key="filtering ? null : logKey"
        :league="filters.trade.league"
        :ninja-fits="ninjaFits" />
    </teleport>
    <div ref="scrollEl" class="w-pc-scroll layout-column overflow-y-auto overflow-x-hidden">
      <table class="w-pc-table table-stripped w-full" data-tour="listings">
        <thead>
          <tr class="text-left">
            <th :class="[$style.tableHeading, 'text-right']">
              <div class="px-2">{{ t(':price') }}</div>
            </th>
            <th :class="$style.tableHeading">
              <div class="px-2">&nbsp;</div>
            </th>
            <th v-if="item.stackSize" :class="$style.tableHeading">
              <div class="px-2">{{ t(':stock') }}</div>
            </th>
            <th v-if="showItemLevel" :class="$style.tableHeading">
              <div class="px-2">{{ t(':item_level') }}</div>
            </th>
            <!-- woke: a gem's list has two columns more beside its tags: closer together, or Listed is cut off. -->
            <th v-if="item.category === 'Gem'" :class="$style.tableHeading">
              <div class="px-1">{{ t(':gem_level') }}</div>
            </th>
            <th v-if="showQuality" :class="$style.tableHeading">
              <div :class="item.category === 'Gem' ? 'px-1' : 'px-2'">{{ t(':quality') }}</div>
            </th>
            <th v-if="showSockets" :class="$style.tableHeading" title="Sockets. Gold: all six linked. Blue: six sockets, not all linked.">
              <div class="px-2">Sockets</div>
            </th>
            <th v-if="showRunes" :class="$style.tableHeading" title="Augment sockets, with the rune or soul core in each. A hollow ring is an empty socket.">
              <div class="px-2">Runes</div>
            </th>
            <th v-for="col in shownColumns" :key="col.key" :class="[$style.tableHeading, 'w-pc-stat-head']" :title="col.title">
              <div>{{ col.label }}<span v-if="localRange(col)" class="w-pc-local-chip" :title="`Filtered here: ${localRange(col)}`">{{ localRange(col) }}</span></div>
            </th>
            <th v-if="hiddenColumns.length" :class="[$style.tableHeading, 'w-pc-stat-head']" :title="hiddenColumns.map(col => col.title).join('\n')">
              <div class="w-pc-stat-more">+{{ hiddenColumns.length }}<span v-for="col in hiddenColumns.filter(c => localRange(c))" :key="col.key" class="w-pc-local-chip" :title="`${col.title}: filtered here, ${localRange(col)}`">{{ col.label }} {{ localRange(col) }}</span></div>
            </th>
            <th v-if="showSeller" class="w-full" :class="$style.tableHeading">
              <div class="px-2">{{ t(':seller') }}</div>
            </th>
            <th :class="[$style.tableHeading, 'text-right', { 'w-full': !showSeller }]" title="Point at any row to light up that seller's other listings. Sellers with several listings get a colour and a count." data-goto-spot="seller-hover">
              <div class="px-2">{{ t(':listed') }}</div>
            </th>
          </tr>
        </thead>
        <tbody ref="listBody">
          <tr v-if="shownColumns.length" class="w-pc-yours" title="Orange: their number is higher than yours. Blue: lower. The further from yours, the stronger the colour.">
            <td class="px-2 w-pc-yours-tag">Yours</td>
            <td />
            <td v-if="item.stackSize" />
            <td v-if="showItemLevel" class="px-2 text-right">{{ item.itemLevel }}</td>
            <td v-if="item.category === 'Gem'" />
            <td v-if="showQuality" />
            <td v-if="showSockets && showColours" class="px-2 w-pc-sockets" :title="`Your sockets: ${item.sockets?.linked ? item.sockets.linked + 'L' : ''}`"><span class="w-pc-sdots"><i v-for="(d, i) of ownSocketDots(item.sockets?.layout)" :key="i" :class="['w-pc-sdot', d.colour, { link: d.link }]" /></span></td>
            <td v-else-if="showSockets" class="px-2 w-pc-sockets" :class="item.sockets?.linked === 6 ? 'l6' : ''">{{ item.sockets?.linked ? `${item.sockets.linked}L` : '' }}</td>
            <td v-if="showRunes" class="px-2 w-pc-sockets" :title="`Your item: ${item.runeSockets ?? 0} augment sockets`">{{ item.runeSockets ? `${item.runeSockets}S` : '' }}</td>
            <td v-for="col in shownColumns" :key="col.key" class="w-pc-stat" :class="{ 'w-dim': col.yours == null }" :title="col.yours == null ? 'Your item hasn\'t got this mod' : undefined">{{ col.yours ?? '–' }}</td>
            <td v-if="hiddenColumns.length" />
            <td v-if="showSeller" />
            <td />
          </tr>
          <template v-if="tableLoading">
            <tr v-for="i in skeletonRows" :key="i">
              <td colspan="100" class="px-2"><span class="w-pc-skel" :style="{ width: 30 + ((i * 17) % 45) + '%' }" /></td>
            </tr>
          </template>
          <template v-else>
            <tr v-for="row in rows" :key="row.key"
              :class="{
                'w-pc-ignored': row.dropped,
                'w-pc-in-range': inRange(row),
                'w-pc-stale': row.band === 'stale' && !row.dropped && !allStale,
                'w-pc-same-seller': !!litSeller && row.lead.accountName === litSeller
              }"
              :style="sellerColour(row.lead) ? { '--w-seller': sellerColour(row.lead) } : undefined"
              :title="!row.lead.tipItem && !gemTip(row.lead) ? rowTitle(row) : undefined"
              :data-item-tip="row.lead.tipItem || gemTip(row.lead) ? '' : undefined"
              @mouseenter="enterRow($event, row)"
              @mouseleave="leaveRow(row)"
              :data-whisper-copied="whisperCopied === row.key ? '' : undefined"
              @mousedown.middle.prevent
              @auxclick.middle="copyWhisper($event, row)"
              @contextmenu="row.lead.tipItem && openItemMenu($event, pobMenuRef(row.lead.tipItem))">
              <td class="px-2 whitespace-nowrap text-right">
                <span class="w-pc-price">
                  <span class="w-pc-amount" :class="{ 'line-through': strikesAsk(row.lead.priceCurrency) }">{{ row.lead.priceAmount }}</span>
                  <img v-if="coinFor(row.lead.priceCurrency)" class="w-pc-coin" :src="coinFor(row.lead.priceCurrency)" :alt="row.lead.priceCurrency">
                  <!-- woke: a short word after the coin, so an exalt never reads as a divine. -->
                  <span v-if="coinFor(row.lead.priceCurrency)" class="w-pc-unit w-pc-coin-word" data-coin-word>{{ COIN_WORD[row.lead.priceCurrency] }}</span>
                  <span v-else class="w-pc-unit">{{ row.lead.priceCurrency }}</span>
                  <!-- woke: the price in your unit, dimmed, when the seller asked in another. -->
                  <!-- One slot on every row once any row has one, so the coins keep one edge. -->
                  <span v-if="anyYours" class="w-pc-unit w-pc-yours" :data-your-unit="yourUnit(row.lead) ? '' : undefined">{{ yourUnit(row.lead) }}</span>
                </span>
              </td>
              <td :class="item.category === 'Gem' ? 'px-1' : 'px-2'">
                <span class="w-pc-count">
                  <!-- woke: the hideout / stash icon first, so it stays in one place whatever the count. -->
                  <!-- woke: with any door in the list, the door and the count sit in a zone as wide as
                       the slid-out "Travel", so it covers only them, never the tags after. -->
                  <span class="w-pc-travel-zone" :class="{ 'w-pc-travel-zone-wide': anyTravel }">
                  <span v-if="!row.lead.hasFee" :class="$style.stashListing" :title="row.lead.hasNote ? 'Stash listing' : 'Stash listing without a price note'">
                    <img :class="$style.stashIcon" src="/images/stash.png">
                    <i v-if="!row.lead.hasNote" class="fas fa-question" />
                  </span>
                  <!-- woke: the trip's state shows on the door itself (spinner, tick, amber "!", a rate
                       limit's seconds, dim once the pass is too old); the Listed time never changes. -->
                  <button v-else-if="row.lead.hideoutToken && !row.lead.isMine" type="button" class="w-pc-travel"
                    v-bind="doorAttrs(row.lead.hideoutToken)"
                    @click.stop="travel(row.lead)"><span class="w-pc-travel-face"><i v-if="door(row.lead.hideoutToken).icon" :class="door(row.lead.hideoutToken).icon" /><span v-else class="w-pc-travel-count" data-travel-count>{{ door(row.lead.hideoutToken).count }}</span><span class="w-pc-travel-label">{{ door(row.lead.hideoutToken).label }}</span></span><span v-if="door(row.lead.hideoutToken).mark" class="w-pc-travel-mark" aria-hidden="true">{{ door(row.lead.hideoutToken).mark }}</span></button>
                  <!-- woke: signed out, the site sends no travel pass: a dim door that opens sign-in, then searches again. -->
                  <button v-else-if="needsSignIn && !row.lead.isMine" type="button" class="w-pc-travel w-pc-travel-signin"
                    :class="{ 'w-pc-travel-on': signingIn }" :disabled="signingIn" data-travel-sign-in
                    :title="SIGN_IN_TITLE" :aria-label="SIGN_IN_TITLE"
                    @click.stop="signInToTravel"><span class="w-pc-travel-face"><i class="fas fa-door-closed" /><span class="w-pc-travel-label">Sign in</span></span></button>
                  <span v-else-if="anyIcon" class="w-pc-travel-gap" aria-hidden="true" />
                  <span v-if="showCountBar" class="w-pc-count-bar" :class="{ invisible: row.count < 2 }"><span :style="{ width: Math.round(row.count / maxCount * 100) + '%' }" /></span>
                  <!-- woke: the count keeps its slot on every row, so the tags after it line up. -->
                  <span v-if="countSlot" class="w-pc-count-n"><template v-if="row.count > 1"><span class="font-sans">×</span>{{ row.count }}</template></span>
                  </span>
                  <span v-if="row.dropped && FIX_TAG[row.dropped]" class="w-pc-tag">{{ FIX_TAG[row.dropped] }}</span>
                  <span v-if="row.lead.corrupted" class="w-pc-tag" :class="{ 'w-pc-tag-fit': anyTwice }" :data-fit="anyTwice ? 'Twice Corrupted' : undefined">{{ row.lead.twiceCorrupted ? 'Twice Corrupted' : 'Corrupted' }}</span>
                  <!-- woke: a beast's chance to survive the Blood Altar; the trade site can't filter by it. -->
                  <span v-if="beastKeep(row.lead) != null" class="w-pc-tag w-pc-tag-up" data-beast-keep
                    :title="`${beastKeep(row.lead)}% chance not to be consumed when sacrificed at the Blood Altar`">{{ beastKeep(row.lead) }}% keep</span>
                  <!-- woke: a Valdo map listing's mods your template rates (Bad, Care, Want), so they show without a filter. -->
                  <template v-if="valdoMarking">
                    <span v-for="m in valdoMarks(row.lead).slice(0, 3)" :key="m.label" :class="[$style.valdoMark, $style[`mark_${m.rating}`]]"
                      :title="`${MARK_WORD[m.rating]}: ${m.label}`" :data-valdo-mark="m.rating">{{ m.label }}</span>
                    <span v-if="valdoMarks(row.lead).length > 3" class="w-dim text-xs" :title="valdoMarks(row.lead).slice(3).map(m => `${MARK_WORD[m.rating]}: ${m.label}`).join('\n')">+{{ valdoMarks(row.lead).length - 3 }}</span>
                  </template>
                </span>
              </td>
              <td v-if="item.stackSize" class="px-2 text-right">{{ row.lead.stackSize }}</td>
              <td v-if="showItemLevel" class="px-2 whitespace-nowrap text-right">{{ row.lead.itemLevel }}</td>
              <td v-if="item.category === 'Gem'" class="pl-1 whitespace-nowrap">{{ row.lead.level }}<span v-if="row.lead.corruptLevel" class="w-pc-corrupt-lvl" data-corrupt-level
                :title="`${Number.parseInt(row.lead.level ?? '0', 10) - row.lead.corruptLevel} from the gem, +${row.lead.corruptLevel} from corruption`"> +{{ row.lead.corruptLevel }}</span></td>
              <td v-if="showQuality" class="whitespace-nowrap text-blue-400 text-right" :class="item.category === 'Gem' ? 'px-1' : 'px-2'">{{ row.lead.quality }}</td>
              <td v-if="showSockets && showColours" class="px-2 whitespace-nowrap w-pc-sockets" :title="socketSummary(row.lead.listedItem?.sockets).text"><span class="w-pc-sdots"><i v-for="(d, i) of socketDots(row.lead.listedItem?.sockets)" :key="i" :class="['w-pc-sdot', d.colour, { link: d.link }]" /></span></td>
              <td v-else-if="showSockets" class="px-2 whitespace-nowrap w-pc-sockets" :class="socketSummary(row.lead.listedItem?.sockets).tone">{{ socketSummary(row.lead.listedItem?.sockets).text }}</td>
              <td v-if="showRunes" class="px-2 whitespace-nowrap w-pc-sockets"><span class="w-pc-runes"><template v-for="(r, i) of runeSlots(row.lead.listedItem)" :key="i"><img v-if="r.name && r.icon" :src="r.icon" alt="" :title="r.name" class="w-pc-rune"><i v-else-if="r.name" :title="r.name" class="w-pc-rune-full" /><i v-else class="w-pc-rune-empty" title="Empty socket" /></template></span></td>
              <td v-for="col in shownColumns" :key="col.key" class="w-pc-stat" :class="toneClass(row.lead, col)" :style="toneStyle(row.lead, col)">{{ formatStatValue(statValue(row.lead, col), col) }}</td>
              <td v-if="hiddenColumns.length" />
              <td v-if="showSeller" class="px-2 whitespace-nowrap">
                <span v-if="row.lead.isMine" class="w-pc-you">{{ t('You') }}</span>
                <span v-else class="w-pc-age" style="text-align: left;">{{ showSeller === 'ign' ? row.lead.ign : row.lead.accountName }}</span>
              </td>
              <!-- woke: hovering the time names the seller on each of their rows, beside the time so no column moves. -->
              <!-- woke: a seller with several rows gets a colour edge and their row count, always on. -->
              <td class="px-2 w-pc-age w-pc-age-seller" :class="[row.tone && `w-pc-age-${row.tone}`, { 'w-pc-seller-mark': !!sellerColour(row.lead) }]">
                <span v-if="!showSeller && row.lead.isMine" class="w-pc-you mr-1">{{ t('You') }}</span>
                <span class="w-pc-age-inner" data-seller-hover
                  @mouseenter="enterSeller(row.lead)"
                  @mouseleave="leaveSeller($event, row)">
                  <!-- woke: a lit seller's name sits left of the time, so the time stays readable. -->
                  <span v-if="namedRow(row)" class="w-pc-seller-over" data-no-item-tip="a seller's account name, not an item">{{ sellerShort(row.lead) }}</span>
                  <span :class="[$style.accountStatus, $style[row.status]]"></span>
                  <span v-if="sellerColour(row.lead)" class="w-pc-seller-n" data-seller-rows :title="`${sellerShort(row.lead)} has ${sellerRows.get(row.lead.accountName)} rows here. Point at one to light up the rest.`">×{{ sellerRows.get(row.lead.accountName) }}</span>
                  <span>{{ row.ageText || row.lead.relativeDate }}</span>
                </span>
              </td>
            </tr>
            <!-- woke: the currency chip left nothing to show. -->
            <tr v-if="currency !== 'all' && !bulk && !narrow && !currencyCount && loadedCount && listSettled && list" class="w-pc-local-hint" data-currency-empty>
              <td colspan="100" class="px-2">No listings priced in {{ currencyWhat(currency) }} among the {{ loadedCount }} loaded.</td>
            </tr>
            <!-- woke: the search found nothing. Merchant only on a new league's first days finds
                 little (1.0: Stone of Lazhwar had none, in-person sellers had plenty): one click
                 searches every online seller instead. -->
            <tr v-if="list && listSettled && !stale && list.total === 0 && !fewWhites" class="w-pc-local-hint" data-no-listings>
              <td colspan="100" class="px-2">
                <span>No listings{{ merchantOnly ? ' from Merchant sellers' : '' }}.</span>
                <button v-if="merchantOnly" type="button" class="w-pc-local-go w-pc-any-seller" data-search-everyone
                  title="Turn Merchant only off and search again: every online seller, in person too."
                  @click="searchEveryone">Search every online seller</button>
              </td>
            </tr>
            <!-- woke: a white base searched as Normal: whites are listed far less often than crafted copies of
                 their base. Under 3 found, one click searches any rarity. -->
            <tr v-if="fewWhites" class="w-pc-local-hint" data-few-whites>
              <td colspan="100" class="px-2">
                <span>{{ list!.total === 0 ? `No white ${whiteBase} listed${merchantOnly ? ' by Merchant sellers' : ''}.` : `Only ${list!.total} white ${whiteBase} listed.` }}</span>
                <button type="button" class="w-pc-local-go" data-search-any-rarity
                  title="Set the rarity chip to Any and search again: magic and rare copies of this base too, which may carry mods."
                  @click="searchAnyRarity">Search any rarity</button>
                <button v-if="merchantOnly && list!.total === 0" type="button" class="w-pc-local-go w-pc-any-seller" data-search-everyone
                  title="Turn Merchant only off and search again: every online seller, in person too."
                  @click="searchEveryone">Search every online seller</button>
              </td>
            </tr>
            <!-- woke: Keep only filters what's loaded, never the search: say so. -->
            <tr v-if="keepOnly && isBeast && list && listSettled" class="w-pc-local-hint w-pc-keep-hint" data-keep-only-hint>
              <td colspan="100" class="px-2">The trade site can't search for this mod, so Keep only filters the listings already loaded: {{ keepCount || 'none' }} of the {{ loadedCount }} {{ allLoaded ? 'listings the search found' : 'loaded' }} {{ keepCount === 1 ? 'has' : 'have' }} it.{{ canPricier ? ' Pricier loads more.' : '' }}{{ keepNote ? ` ${keepNote}` : '' }}</td>
            </tr>
            <!-- woke: Valdo skips hid most of what loaded: Pricier loads more. -->
            <tr v-if="valdoShort" class="w-pc-local-hint" data-valdo-short>
              <td colspan="100" class="px-2">{{ fitCount ? `Only ${fitCount}` : 'None' }} of the {{ loadedCount }} loaded {{ fitCount === 1 ? 'listing has' : 'listings have' }} no mod you skip{{ canPricier ? '. Pricier loads more.' : '.' }}</td>
            </tr>
            <!-- woke: few rows fit: suggest a search, unless the search's every listing is already here. -->
            <tr v-if="shortList" class="w-pc-local-hint">
              <td colspan="100" class="px-2">
                <span>{{ fitCount ? `Only ${fitCount}` : 'None' }} of the {{ loadedCount }} {{ allLoaded ? 'listings the search found' : 'loaded' }} fit{{ allLoaded ? ': searching again finds no more' : '' }}.</span>
                <span v-if="!allLoaded" class="w-pc-local-go">Search for these filters ↑</span>
              </td>
            </tr>
          </template>
        </tbody>
        <!-- woke: Load more: just the button, no notes ("too much slop text"); under the last listing, on a click only. In the foot, so tests and
             code counting the body's rows never count it. -->
        <tfoot v-if="moreRow">
          <tr class="w-pc-local-hint w-pc-more" data-load-more-row>
            <td colspan="100" class="px-2">
              <template v-if="morePages || loadingMore">
                <button type="button" class="w-pc-bulk" data-load-more :disabled="loadingMore || moreWaitIn > 0"
                  :title="moreTitle" @click="loadMoreRows"><i v-if="loadingMore" class="fas fa-spinner fa-spin mr-1" />{{ loadingMore ? 'Loading' : moreFailed === NO_ANSWER ? 'Try again' : 'Load more' }}<span v-if="moreWaitIn > 0" class="ml-1" data-load-more-wait>{{ moreWaitClock }}</span></button>
              </template>
              <template v-else>
                <button v-if="canPricier" type="button" class="w-pc-bulk" data-load-more-pricier :disabled="fetching"
                  :title="pricierTitle" @click="pricier">Pricier<span v-if="pricierNote" class="ml-1">{{ pricierNote }}</span></button>
                <button v-else type="button" class="w-pc-bulk" title="Open this search on the trade site" @click="openTradeLink">{{ t('Browser') }}</button>
              </template>
              <span v-if="moreFailed" class="w-warn">{{ moreFailed }}</span>
            </td>
          </tr>
        </tfoot>
      </table>
    </div>
    <!-- woke: what changes what these listings mean: bait, walls, one seller, no divine rate, a rare
         searched with no mods. They sat under the price row's flag before it went. -->
    <div v-if="list && listSettled && listWarnings.length" class="w-pc-warnings" data-listing-warnings>
      <div v-for="w of listWarnings" :key="w"><span class="w-warn">⚑</span> {{ w }}</div>
    </div>
    <div class="w-pc-foot" :class="{ invisible: !(listSettled && list && (rows.length || bulk || currency !== 'all')) }"
      title="Prices come from the cheapest listings the trade site returned"><!-- woke: only why rows are hidden or old; the count is the toolbar's (pick A, 2026-12-19). --><template v-if="list"><span v-if="allStale && !narrow" class="w-warn">{{ allInstant ? 'All unsold for over a week' : 'All over a week old, so they may be gone' }}</span><span v-if="currency !== 'all'">{{ currencyCount || 'None' }} in {{ currencyWhat(currency) }}</span><span v-if="bulk && !narrow">{{ bulkSellers || 'No' }} bulk {{ bulkSellers === 1 ? 'seller' : 'sellers' }}</span><span v-if="valdoHiddenCount && !narrow">{{ valdoHiddenCount }} hidden by your Valdo Has / Not</span><span v-if="keepHiddenCount && !narrow">{{ keepHiddenCount }} without the keep mod hidden</span></template>&nbsp;</div>
  </div>
  <ui-error-box v-else>
    <template #name>{{ t(':error') }}</template>
    <p v-if="rateLimited">The trade site is limiting requests. Searching again too soon makes the wait longer.</p>
    <AllowanceWhy v-if="rateLimited" />
    <p v-else-if="error.includes('JSON')">{{ t('app.leagues_failed_help') }}</p>
    <p v-else>Error: {{ error }}</p>
    <template #actions>
      <button class="btn" :disabled="retryIn > 0" @click="execSearch">{{ t('Retry') }}<template v-if="retryIn > 0"> ({{ retryIn }}s)</template></button>
      <button class="btn" @click="openTradeLink">{{ t('Browser') }}</button>
    </template>
  </ui-error-box>
</template>

<script lang="ts">
import { asksOf, lastAsks } from '@/web/woke/price-insight/last-asks'
import { defineAsyncComponent, defineComponent, computed, nextTick, watch, onUnmounted, PropType, inject, shallowReactive, shallowRef, ShallowRef, toRaw } from 'vue'
import { settleRows } from '@/web/woke/ui/motion'
import { coinSrc, type CoinUnit } from '@/web/woke/ui/coins'
import { useWidth } from '@/util/vue'
import { hideTip, showTip, showTipAt } from '@/web/woke/ui/tooltip/tooltip'
import { openItemMenu } from '@/web/woke/ui/tooltip/item-menu'
import { copyText } from '@/web/woke/ui/copy'
import { toast } from '@/web/woke/ui/layer'
import { pobMenuRef } from '@/web/woke/pob-builds/item-menu-ref'
import { listingDetail } from '@/web/woke/price-insight/listing-tip-detail'
import { gemListingTip } from '@/web/woke/price-insight/gem-listing-tip'
import { showRefTipAt } from '@/web/woke/ui/tooltip/item-tip'
import { useI18nNs } from '@/web/i18n'
import UiErrorBox from '@/web/ui/UiErrorBox.vue'
import { requestTradeResultList, requestResults, createTradeRequest, clearTradeCache, PricingResult, SearchResult } from './pathofexile-trade'
import { getTradeEndpoint, preventQueueCreation, RATE_LIMIT_RULES } from './common'
import { forActiveGame, tradeSitePath } from './poe2-trade'
import { clearDriverCaches } from '@/web/woke/price-insight/drivers'
import { AppConfig, rootFontPx } from '@/web/Config'
import { PriceCheckWidget } from '@/web/overlay/interfaces'
import { ItemFilters, FilterOrGroup } from '../filters/interfaces'
import { nameAtTier } from '../filters/waystone-tier'
import { ParsedItem } from '@/parser'
import { isPoe2Data } from '@/assets/data'
import { ItemCategory } from '@/parser/meta'
import { socketSummary, socketDots, ownSocketDots, runeSlots } from '@/web/woke/price-insight/listing-tip'
import { beastKeepChance } from '@/web/woke/shared/beast-keep'
import { artificialSlowdown } from './artificial-slowdown'
import { isRateLimitError, useRetryCountdown, waitClock } from './retry-countdown'
import { priceCheckTag, type TradeCallTag } from '@/web/woke/trade-allowance/type-label'
import { AskAgain } from './ask-again'
import { NO_ANSWER, isNoAnswer } from './ask-site'
import NoAnswer from './NoAnswer.vue'
import OnlineFilter from './OnlineFilter.vue'
import SlowAnswer from './SlowAnswer.vue'
import TradeLinks from './TradeLinks.vue'
import { proposeSearchName } from '@/web/woke/trade-searches/propose-name'
import PriceVerdict from '@/web/woke/price-insight/PriceVerdict.vue'
import { useInsight } from '@/web/woke/price-insight/useInsight'
import { buildInsight, FIX_TAG, toChaos, yourUnitText } from '@/web/woke/price-insight/insight'
import { groupListings, sortByValue, rowTitle, ListingRow } from '@/web/woke/price-insight/listing-rows'
import { foldSellerListings, sellerRuns } from '@/web/woke/price-insight/fold-seller'
import type { ResultsState } from '@/web/woke/price-insight/local-filter'
import { pickAllColumns, listingStatValue, formatStatValue, statTone, statColumnsThatFit, StatColumn } from '@/web/woke/price-insight/stat-columns'
import { bulkOnly, bulkSellerCount, BULK_ENOUGH } from '@/web/woke/price-insight/bulk-sellers'
import { CURRENCY_ENOUGH, CHAOS_HUNT_LIMIT, chaosMayHide, strikesAsk, hasCurrencyChoice, nextCurrencyView, inCurrency, currencyTitle, currencyCoins, currencySteps, currencyWhat, type CurrencyView } from '@/web/woke/price-insight/price-currency'
import { nowMinute } from '@/web/woke/ui/format'
import { textScale } from '@/web/woke/ui/text-scale'
import '@/web/woke/price-insight/price-table.css'
import { useCheckLog } from '@/web/woke/price-insight/useCheckLog'
import { travelState, travelToHideout, travelDoor, travelNow, watchTravelPasses, travelNeedsSignIn, travelSignIn, signInForTravel } from '@/web/woke/hideout-travel/travel'
import { personalSignedIn } from '@/web/woke/personal'
import { isBlankRareSearch, ninjaFitsSearch, socketColoursOn } from '@/web/woke/price-insight/search-scope'
import { activeSkipKeys, listingMarks, listingModLines, valdoHides, valdoHidden, valdoListingMods, valdoNeed, valdoProfile } from '@/web/woke/valdo/skips'
import type { ListingMark } from '@/web/woke/valdo/skips'

const SIX_SOCKETS = new Set<string>([ItemCategory.BodyArmour, ItemCategory.Bow, ItemCategory.Staff, ItemCategory.Warstaff, ItemCategory.TwoHandedAxe, ItemCategory.TwoHandedMace, ItemCategory.TwoHandedSword])

const slowdown = artificialSlowdown(900)

const SKELETON_ROWS = 8
// woke: fewer rows than this after filtering here gets Load more or a Search hint.
const SHORT_LIST = 5
// woke: a white base search finding fewer than this offers a search of any rarity.
const FEW_WHITES = 3
const COINS: Record<string, CoinUnit> = { chaos: 'chaos', divine: 'div', exalted: 'ex' }
const COIN_WORD: Record<string, string> = { chaos: 'c', divine: 'div', exalted: 'ex' }
// woke: a seller with several rows gets one of these, so their rows match at a glance.
const SELLER_TONES = ['var(--w-info)', 'var(--w-mod-vestigial)', 'var(--w-mod-pseudo)', 'var(--w-mod-foulborn)']
const API_FETCH_LIMIT = 100
// woke: pages one Load more click adds (ten listings each).
const MORE_PAGES = 2
// The first page says its wait at once, on the strip. Later pages may stand in
// line this long under listings already shown; any longer and Load more asks for them.
const FIRST_PAGE_WAIT_MS = 1500
const NEXT_PAGE_WAIT_MS = 15_000
const MIN_NOT_GROUPED = 7
const MIN_GROUPED = 10

// Room the table's other columns take, in px at normal text size.
const WIDTH_BASE = 200 // price (its coin word fits in the slack), count, listed
const WIDTH_NUMBER_COLUMN = 44
// Six socket dots need more than a number column.
const WIDTH_SOCKET_DOTS = 40
// The Runes column: its padding, then one rune icon (16px and a 2px gap) a socket.
const WIDTH_RUNE_CELL = 16
const WIDTH_RUNE = 18
const WIDTH_SELLER = 90
const WIDTH_SELLER_COUNT = 22 // a repeat seller's ×N by the Listed time
const WIDTH_TAG = 60
// "Twice Corrupted" is longer than the other tags.
const WIDTH_TAG_TWICE = 40
// A filtered column's range in its header ("≥121"); folded into "+N", its name goes with it.
const WIDTH_LOCAL_CHIP = 11
const WIDTH_LOCAL_CHAR = 7
// Clean, corrupted and twice-corrupted copies sell differently: they never share a row.
const corruptKind = (r: PricingResult) => r.corrupted ? (r.twiceCorrupted ? 2 : 1) : 0
const WIDTH_STASH_ICON = 24
// Room the hovered door's "Travel" needs past the door (24, above): all of it
// with no count beside it, less where the count already takes some.
const WIDTH_TRAVEL_LABEL = 44
const WIDTH_TRAVEL_LABEL_BY_COUNT = 12
// The dim door on merchant rows when signed out (no travel pass).
const SIGN_IN_TITLE = 'Travel needs a pathofexile.com sign-in: the trade site only sends the travel pass to signed-in searches. Click to sign in.'

// sameStats: a seller's listings only count as one when their stat columns match.
function useTradeApi (sameStats: (a: PricingResult, b: PricingResult) => boolean, tagOf: () => TradeCallTag, itemOf: () => unknown) {
  let searchId = 0
  let collapseMerchant = false
  const error = shallowRef<string | null>(null)
  // woke: the trade site asked for a wait ("Retry after N seconds"): the last listings
  // stay on screen, at full strength, under a wait strip.
  const limitWait = shallowRef<string | null>(null)
  // The trade site never answered: loading stops, and the player says when to ask again.
  const noAnswer = shallowRef(false)
  // The same for a later page, under the listings that did load.
  const pageNoAnswer = shallowRef(false)
  // This search's requests the site never answered. More pages asked for before one of those aren't
  // sent after it: the player presses again.
  let givenUp = 0
  // The listings kept under either came from an earlier search of this item, not this one.
  const limitOld = shallowRef(false)
  // What the listings on screen were searched for: a wait never brings back another item's.
  let shownItem: unknown = null
  let shownQuery = ''
  // Each search has its own: a press never asks again for an item moved on from.
  const again = shallowRef(new AskAgain())
  const fetching = shallowRef(false)
  const searchResult = shallowRef<SearchResult | null>(null)
  const fetchResults = shallowRef<PricingResult[]>([])

  // woke: a seller's corrupted and clean copies stay apart, and so do their different prices.
  const groupedResults = computed(() => foldSellerListings(fetchResults.value, {
    foldFee: collapseMerchant,
    same: (added, result) => corruptKind(added) === corruptKind(result) && sameStats(added, result)
  }))

  // The search the pages below belong to, and how many of its ids are fetched.
  // woke: after Pricier, the pages come from its search instead.
  let source: SearchResult | null = null
  // The trade site found more than the ids it handed back (it hands back 100 at most).
  const sourceCapped = shallowRef(false)
  let fetched = 0
  // The last ten of them are still on their way.
  let pageLoading = false
  let pages: Promise<void> = Promise.resolve()
  const morePages = shallowRef(false)
  // woke: ids handed back but not loaded yet (the Load more row's count).
  const leftToLoad = shallowRef(0)
  function settleMore (src: SearchResult | null) {
    morePages.value = src != null && canFetchMore(src)
    leftToLoad.value = src ? Math.max(0, Math.min(src.result.length, API_FETCH_LIMIT) - fetched) : 0
  }

  // Said under the listings, unless the strip over them says it.
  function sayNoAnswer (): string {
    if (!noAnswer.value) pageNoAnswer.value = true
    return NO_ANSWER
  }

  function readPage (_searchId: number, { id }: SearchResult, ids: string[], mostWait: number, isWanted = () => true) {
    return requestResults(id, ids, { accountName: AppConfig().accountName, tag: tagOf(), again: again.value, mostWait, afterWaiting: mostWait === NEXT_PAGE_WAIT_MS, isCurrent: () => _searchId === searchId && isWanted() })
      .catch(err => { if (isNoAnswer(err) && _searchId === searchId) givenUp += 1; throw err })
  }

  function fetchPage (_searchId: number, _searchResult: SearchResult, into: PricingResult[]) {
    const ids = _searchResult.result.slice(fetched, fetched + 10)
    fetched += 10
    pageLoading = true
    return readPage(_searchId, _searchResult, ids, NEXT_PAGE_WAIT_MS)
      .then(
        results => {
          if (_searchId === searchId) {
            pageLoading = false
            pageNoAnswer.value = false
            // Under older listings the strip stays: it's the newer search that got no answer.
            if (!into.length) noAnswer.value = false
            into.push(...results)
          }
        },
        // A failed page can be asked for again.
        err => { if (_searchId === searchId) { pageLoading = false; fetched -= 10 } throw err })
  }

  function canFetchMore (_searchResult: SearchResult) {
    return fetched < _searchResult.result.length && fetched < API_FETCH_LIMIT
  }

  /** @param oneByOne the second page waits for the first: a site that doesn't answer is asked once */
  async function search (filters: ItemFilters, stats: FilterOrGroup[], oneByOne = false) {
    searchId += 1
    const _searchId = searchId
    fetching.value = true
    morePages.value = false
    leftToLoad.value = 0
    let done!: () => void
    pages = new Promise(resolve => { done = resolve })
    // What was on screen, put back if the trade site refuses this search for now. A page
    // still loading has counted its ids already; it won't arrive now, so it doesn't count.
    const kept = { result: searchResult.value, rows: fetchResults.value, source, fetched: pageLoading ? Math.max(0, fetched - 10) : fetched, capped: sourceCapped.value, item: shownItem, query: shownQuery }
    let query = ''
    try { query = `${filters.trade.league}|${JSON.stringify(createTradeRequest(filters, stats))}` } catch { query = `failed:${searchId}` }
    const item = toRaw(itemOf())
    try {
      error.value = null
      limitWait.value = null
      noAnswer.value = false
      pageNoAnswer.value = false
      again.value = new AskAgain()
      limitOld.value = false
      searchResult.value = null
      source = null
      sourceCapped.value = false
      const _fetchResults: PricingResult[] = shallowReactive([])
      fetchResults.value = _fetchResults
      fetched = 0
      pageLoading = false

      const request = createTradeRequest(filters, stats)
      const _searchResult = await requestTradeResultList(request, filters.trade.league, false, false, tagOf(), () => _searchId === searchId, again.value)
      if (_searchId !== searchId) {
        return
      }
      searchResult.value = _searchResult
      source = _searchResult
      shownItem = item
      shownQuery = query
      sourceCapped.value = _searchResult.total > _searchResult.result.length
      collapseMerchant = filters.trade.collapseMerchant
      const searchedCurrency = filters.trade.currency

      // first two req are parallel (but one by one on Try again), then sequential on demand
      {
        // Refused, the first page's wait is told at once, and the second isn't sent.
        let isRefused = false
        const r1 = (_searchResult.result.length > 0)
          ? readPage(_searchId, _searchResult, _searchResult.result.slice(0, 10), FIRST_PAGE_WAIT_MS)
              .then(results => { if (_searchId === searchId) _fetchResults.push(...results) })
          : Promise.resolve()
        const r2 = (_searchResult.result.length > 10)
          ? (oneByOne ? r1 : Promise.resolve())
              .then(() => readPage(_searchId, _searchResult, _searchResult.result.slice(10, 20), NEXT_PAGE_WAIT_MS, () => !isRefused))
              .then(results => r1
                .then(() => { if (_searchId === searchId) _fetchResults.push(...results) }))
          : Promise.resolve()
        fetched = 20
        pageLoading = true
        // woke: a failed second page leaves the first on screen. Loading further pages
        // would leave a hole in the prices, so stop there; Load more asks for it again.
        let failed: { reason: unknown } | null = null
        try {
          // It can fail first: its turn to be looked at comes after the first page's.
          r2.catch(() => {})
          await r1.catch((err) => { isRefused = true; throw err })
          await r2
        } catch (reason) { failed = { reason } }
        if (_searchId === searchId) pageLoading = false
        if (failed) {
          if (_searchId === searchId) fetched = _fetchResults.length ? 10 : 0
          if (!_fetchResults.length) throw failed.reason
          if (_searchId === searchId) pageNoAnswer.value = isNoAnswer(failed.reason)
          return
        }
      }

      async function fetchMore (): Promise<void> {
        if (_searchId !== searchId) return
        // woke: by seller, so one seller's many prices don't end the loading.
        const runs = sellerRuns(groupedResults.value)
        const totalGrouped = runs.length
        const totalNotGrouped = runs.filter(copies => copies <= 2).length
        if (
          (totalNotGrouped < MIN_NOT_GROUPED || totalGrouped < MIN_GROUPED) &&
          canFetchMore(_searchResult)
        ) {
          await fetchPage(_searchId, _searchResult, _fetchResults)
          return fetchMore()
        }
      }
      // A later page failing leaves what already loaded on screen, and ends the opening fetch.
      let halted = false
      await fetchMore().catch((err) => {
        halted = true
        if (!_fetchResults.length) throw err
        if (_searchId === searchId) pageNoAnswer.value = isNoAnswer(err)
      })
      // woke: no chaos listing yet: cheaper ones may sort behind the divines (price-currency.ts).
      // Only while the fetch limit has room; a refused or failed page just ends the hunt.
      for (;;) {
        if (halted || _searchId !== searchId || fetched >= CHAOS_HUNT_LIMIT || !canFetchMore(_searchResult) ||
          !chaosMayHide(_fetchResults, searchedCurrency)) break
        try {
          preventQueueCreation([{ count: 1, limiters: RATE_LIMIT_RULES.FETCH }])
          await fetchPage(_searchId, _searchResult, _fetchResults)
        } catch (err) {
          if (_searchId === searchId) pageNoAnswer.value = isNoAnswer(err)
          break
        }
      }
    } catch (err) {
      if (_searchId === searchId) {
        const message = (err as Error).message
        if (isRateLimitError(message) || isNoAnswer(err)) {
          if (isNoAnswer(err)) { noAnswer.value = true; givenUp += 1 } else limitWait.value = message
          if (kept.result && kept.rows.length && !fetchResults.value.length && kept.item === item) {
            searchResult.value = kept.result
            fetchResults.value = kept.rows
            source = kept.source
            fetched = kept.fetched
            sourceCapped.value = kept.capped
            shownItem = kept.item
            shownQuery = kept.query
            limitOld.value = kept.query !== query
          }
        } else {
          error.value = message
        }
      }
    } finally {
      if (_searchId === searchId) {
        fetching.value = false
        settleMore(source)
      }
      done()
    }
  }

  // woke: on a click only (Bulk, the currency chip, Keep only, Load more): pulls further pages
  // of the same search, ten listings each, until enough() holds, maxPages are in or the search
  // runs out. Searches nothing new. Resolves with a note when the trade site stopped it, else null.
  function loadMore (enough: () => boolean, maxPages = Infinity): Promise<string | null> {
    const _searchId = searchId
    const before = givenUp
    const run = pages.then(async (): Promise<string | null> => {
      const _searchResult = source
      if (_searchId !== searchId || !_searchResult || error.value) return null
      if (givenUp !== before) return sayNoAnswer()
      const into = fetchResults.value
      fetching.value = true
      try {
        for (let page = 0; page < maxPages; page++) {
          if (_searchId !== searchId || enough() || !canFetchMore(_searchResult)) break
          preventQueueCreation([{ count: 1, limiters: RATE_LIMIT_RULES.FETCH }])
          await fetchPage(_searchId, _searchResult, into)
        }
        return null
      } catch (err) {
        if (_searchId !== searchId) return null
        if (isNoAnswer(err)) return sayNoAnswer()
        return (err as Error).message
      } finally {
        if (_searchId === searchId) {
          fetching.value = false
          settleMore(_searchResult)
        }
      }
    })
    pages = run.then(() => {})
    return run
  }

  // woke: on a click only (Pricier): the same search again from `min` up, its listings
  // added after the ones loaded. One trade search. Resolves with a note when the trade
  // site stopped it, 'none' when it found nothing not shown already.
  function loadPricier (filters: ItemFilters, stats: FilterOrGroup[], min: number): Promise<string | null> {
    const _searchId = searchId
    const before = givenUp
    const run = pages.then(async (): Promise<string | null> => {
      if (_searchId !== searchId || !searchResult.value || error.value) return null
      if (givenUp !== before) return sayNoAnswer()
      const into = fetchResults.value
      fetching.value = true
      try {
        const request = createTradeRequest(filters, stats)
        const price = (request.query.filters.trade_filters ??= { filters: {} }).filters
        // The price currency the search asked for stays: only the floor is new.
        price.price = { ...price.price, min } as typeof price.price
        const found = await requestTradeResultList(request, filters.trade.league, false, false, tagOf(), () => _searchId === searchId, again.value)
        if (_searchId !== searchId) return null
        pageNoAnswer.value = false
        const shown = new Set(into.map(r => r.id))
        const src: SearchResult = { ...found, result: found.result.filter(id => !shown.has(id)) }
        source = src
        sourceCapped.value = found.total > found.result.length
        fetched = 0
        if (!src.result.length) return 'none'
        // Two pages, as a search starts with; Bulk and the currency chip load more.
        // A newer search owns the pager from then on: this stops.
        for (let page = 0; page < 2; page++) {
          if (_searchId !== searchId || !canFetchMore(src)) break
          preventQueueCreation([{ count: 1, limiters: RATE_LIMIT_RULES.FETCH }])
          await fetchPage(_searchId, src, into)
        }
        return null
      } catch (err) {
        if (_searchId !== searchId) return null
        if (!isNoAnswer(err)) return (err as Error).message
        givenUp += 1
        return sayNoAnswer()
      } finally {
        if (_searchId === searchId) {
          fetching.value = false
          settleMore(source)
        }
      }
    })
    pages = run.then(() => {})
    return run
  }

  // Listings nobody looks at any more: pages still waiting their turn aren't sent.
  function cancel () { searchId += 1 }

  return { error, limitWait, noAnswer, pageNoAnswer, again, limitOld, searchResult, groupedResults, fetchResults, fetching, morePages, leftToLoad, sourceCapped, search, loadMore, loadPricier, cancel }
}

export default defineComponent({
  components: { NoAnswer, OnlineFilter, SlowAnswer, TradeLinks, UiErrorBox, PriceVerdict, AllowanceWhy: defineAsyncComponent(() => import('@/web/woke/trade-allowance/AllowanceWhy.vue')) },
  emits: ['reset', 'glow', 'any-rarity'],
  props: {
    filters: {
      type: Object as PropType<ItemFilters>,
      required: true
    },
    stats: {
      type: Array as PropType<FilterOrGroup[]>,
      required: true
    },
    item: {
      type: Object as PropType<ParsedItem>,
      required: true
    },
    // Filters changed since this search: the Search row takes the toolbar's place.
    stale: {
      type: Boolean,
      default: false
    },
    // woke: the change needs a new search: the results stay, dimmed, so nothing moves.
    dim: {
      type: Boolean,
      default: false
    },
    // woke: only tighter ranges: the loaded listings are filtered here (local-filter.ts).
    narrow: {
      type: Object as PropType<Extract<ResultsState, { kind: 'narrowed' }> | null>,
      default: null
    }
  },
  setup (props, ctx) {
    const widget = computed(() => AppConfig<PriceCheckWidget>('price-check')!)

    watch(() => props.item, (item) => {
      slowdown.reset(item)
    }, { immediate: true })

    // A newly ticked stat that filters here gets its column too.
    // Mods added under the stats get theirs after the item's own (pickAddedColumns).
    const allColumns = computed(() => pickAllColumns(props.narrow?.stats ?? props.stats, props.filters, props.item))
    const statValue = (listing: PricingResult, col: StatColumn) =>
      listingStatValue(listing.listedItem, col, props.item.category)

    const { error, limitWait, noAnswer, pageNoAnswer, again, limitOld, searchResult, groupedResults, fetchResults, fetching, morePages, leftToLoad, sourceCapped, search, loadMore, loadPricier, cancel } = useTradeApi((a, b) =>
      // A beast's keep and plain copies stay apart: Keep only and the keep tag read the row's lead.
      beastKeep(a) === beastKeep(b) &&
      allColumns.value.every(col => formatStatValue(statValue(a, col), col) === formatStatValue(statValue(b, col), col)),
    () => priceCheckTag(props.item), () => props.item)
    onUnmounted(cancel)
    const { retryIn, rateLimited } = useRetryCountdown(error)
    // The trade wait strip: counts down, drains, and searches once by itself at 0.
    const { retryIn: waitIn, retryFrom: waitFrom } = useRetryCountdown(limitWait)
    watch(waitIn, (left, before) => {
      if (left > 0 || !(before > 0) || !limitWait.value) return
      limitWait.value = null
      search(props.filters, props.stats)
    })
    const refreshNote = shallowRef('')
    // The listings on screen (Valdo skips and Keep only take theirs out) and the search's total.
    const shownCount = computed(() => fetchResults.value.filter(r => r != null && !valdoSkipped(r) && !keepMissing(r)).length)
    const countTitle = computed(() => {
      const list = searchResult.value
      if (!list) return noAnswer.value ? NO_ANSWER : 'Searching the trade site'
      const found = `${list.total}${list.inexact ? '+' : ''}`
      return list.total > shownCount.value
        ? `${shownCount.value} listings shown of the ${found} the search found`
        : `The search found ${found} ${list.total === 1 ? 'listing' : 'listings'}`
    })
    // A tooltip must not outlive the listings it came from.
    onUnmounted(hideTip)
    watch(searchResult, () => { hideTip() })

    // woke: the insight reads the same listings, nothing extra is requested
    // woke: tighter ranges hide what no longer fits; the verdict reads what's left.
    // woke: a Valdo map hides listings with a mod the build skips (valdo/skips.ts).
    const valdoSkips = computed(() => {
      if (!props.item.mapCompletionReward) return null
      const skip = activeSkipKeys()
      const need = valdoNeed.value
      return { skip, need, size: skip.size + need.size }
    })
    // Rated mods on each Valdo listing, by the template's ratings.
    const valdoMarking = computed(() => !!props.item.mapCompletionReward && !!valdoProfile())
    const markCache = new WeakMap<PricingResult, { ratings: object, marks: ListingMark[] }>()
    function valdoMarks (listing: PricingResult): ListingMark[] {
      const p = valdoProfile()
      if (!p) return []
      const hit = markCache.get(listing)
      if (hit && hit.ratings === p.ratings) return hit.marks
      const marks = listingMarks(listing.listedItem, p)
      markCache.set(listing, { ratings: p.ratings, marks })
      return marks
    }
    const MARK_WORD = { deadly: 'Bad', warn: 'Care', good: 'Want' }
    const beastKeep = (listing: PricingResult) => props.item.category === ItemCategory.CapturedBeast
      ? beastKeepChance(listing.listedItem?.explicitMods ?? [])
      : null
    // woke: Keep only: the trade site can't search the keep mod, so the chip hides loaded
    // listings without it. Off until clicked, and off for each new check.
    const isBeast = computed(() => props.item.category === ItemCategory.CapturedBeast)
    const keepOnly = shallowRef(false)
    watch(() => props.item, () => { keepOnly.value = false })
    const keepMissing = (listing: PricingResult) => keepOnly.value && isBeast.value && beastKeep(listing) == null
    const valdoSkipped = (listing: PricingResult) => !!valdoSkips.value?.size && valdoHides(listing.listedItem, valdoSkips.value.skip, valdoSkips.value.need)
    const fits = (listing: PricingResult) => (!props.narrow || props.narrow.fits(listing.listedItem, props.item.category)) && !valdoSkipped(listing) && !keepMissing(listing)
    const filtering = computed(() => props.narrow != null || !!valdoSkips.value?.size || (keepOnly.value && isBeast.value))
    const fitResults = computed(() => filtering.value ? groupedResults.value.filter(fits) : groupedResults.value)
    // woke: what these filters hid here.
    const loadedCount = computed(() => fetchResults.value.filter(r => r != null).length)
    // woke: the row whose whisper a middle-click just copied, for a moment.
    const whisperCopied = shallowRef<string | null>(null)
    const fitCount = computed(() => filtering.value ? fetchResults.value.filter(r => r != null && fits(r)).length : loadedCount.value)
    // The hint's own count: loaded listings with the keep mod, whatever else filters them.
    const keepCount = computed(() => isBeast.value ? fetchResults.value.filter(r => r != null && beastKeep(r) != null).length : 0)
    const keepHiddenCount = computed(() => keepOnly.value && isBeast.value ? fetchResults.value.filter(r => r != null && keepMissing(r)).length : 0)
    const valdoHiddenCount = computed(() => valdoSkips.value?.size ? fetchResults.value.filter(r => r != null && valdoSkipped(r)).length : 0)
    watch([valdoHiddenCount, loadedCount, valdoSkips], ([hidden, loaded, keys]) => {
      valdoHidden.value = keys ? { hidden, loaded } : null
    }, { immediate: true })
    onUnmounted(() => { valdoHidden.value = null })
    // A Valdo map's loaded listings tell the strip which mods exist ("Add a mod").
    watch(loadedCount, () => {
      if (!props.item.mapCompletionReward) return
      const lines = new Set<string>()
      for (const r of fetchResults.value) if (r) for (const l of listingModLines(r.listedItem)) lines.add(l)
      valdoListingMods.value = [...lines]
    })
    onUnmounted(() => { valdoListingMods.value = [] })
    const statusSlot = inject<ShallowRef<HTMLElement | null>>('price-search-status-slot', shallowRef(null))

    const { insight, divine, options: insightOptions } = useInsight(fitResults, computed(() => props.filters.trade.league))
    // woke: Net worth's Listed bar suggests a price from these (no search of its own).
    // Tagged with the item the search was for: a new item can keep these
    // listings shown until its own search, and late pages still arrive.
    let searchedItem: unknown = props.item
    watch(searchResult, () => { searchedItem = props.item }, { flush: 'sync' })
    // Ungrouped: a seller's grouped rows add up their stacks under one price.
    const askRows = computed(() => fetchResults.value.filter((r): r is PricingResult => r != null && fits(r)))
    watch([askRows, divine, searchResult, loadedCount, insight], ([list, d, found, loaded, ins]) => {
      // Narrowed: only the loaded listings that fit count, all of them seen.
      const total = filtering.value ? null : found?.total ?? null
      // The verdict judged grouped rows: a dropped row drops every listing folded into it.
      const dropped = new Map<string, string>()
      for (const r of groupedResults.value) {
        const why = ins.dropped.get(r.id)
        if (why) for (const id of r.memberIds) dropped.set(id, why)
      }
      lastAsks.value = asksOf(list, d ?? null, searchedItem, total, found != null && (filtering.value || loaded >= found.total), loaded, dropped)
    }, { immediate: true })
    onUnmounted(() => { lastAsks.value = null })

    // woke: listings found without a rare's mods say nothing about its price.
    const blankSearch = computed(() => isBlankRareSearch(props.item, props.filters, props.stats))
    const verdictInsight = computed(() => blankSearch.value ? buildInsight([], insightOptions.value) : insight.value)
    // Under the listings: each warning once. The foot already says when they're all old.
    const listWarnings = computed(() => blankSearch.value
      ? ['No mods are ticked, so these listings can’t price this rare. Tick the mods that matter, then search.']
      : verdictInsight.value.signals.filter(sg => sg.kind !== 'old').map(sg => sg.text))

    // A verdict from listings filtered here isn't the search's: it isn't logged under it.
    const logKey = useCheckLog(props, searchResult, verdictInsight, slowdown.isReady, computed(() => filtering.value))

    const showBrowser = inject<(url: string) => void>('builtin-browser')!
    const verdictSlot = inject<ShallowRef<HTMLElement | null>>('price-verdict-slot', shallowRef(null))
    // poe.ninja's chart under the name line (CheckedItem): held with the verdict's place.
    const chartSlot = inject<ShallowRef<HTMLElement | null>>('price-chart-slot', shallowRef(null))

    function makeTradeLink () {
      return (searchResult.value)
        ? `https://${getTradeEndpoint()}${tradeSitePath('search', props.filters.trade.league)}/${searchResult.value.id}`
        : `https://${getTradeEndpoint()}${tradeSitePath('search', props.filters.trade.league)}?q=${JSON.stringify(forActiveGame(createTradeRequest(props.filters, props.stats)))}`
    }

    const { t } = useI18nNs('trade_result')

    const showItemLevel = computed(() => Boolean(props.filters.itemLevel && !props.filters.itemLevel.disabled))
    // Quality gets a column on gems, and on other items once the search asks for it:
    // most gear now has a Quality box, and an unused one mustn't take a stat column's room.
    const showQuality = computed(() => props.item.category === 'Gem' || Boolean(
      props.filters.quality && !props.filters.quality.disabled))
    // woke: items that can have six sockets list them in their own column (Guy's pick "6L / 6S column").
    // PoE 2 has no links or six-socket gear, so no column there.
    const showSockets = computed(() => !isPoe2Data() && props.item.category != null && SIX_SOCKETS.has(props.item.category))
    // woke: PoE 2 gear whose listings have augment sockets: a Runes column with the rune or
    // soul core in each socket. Your own sockets alone don't open it: a column empty on every
    // listing only took room.
    const runeMost = computed(() => {
      if (!isPoe2Data()) return 0
      const most = Math.max(0, ...groupedResults.value.map(r => runeSlots(r.listedItem).length))
      return most && Math.max(most, props.item.runeSockets ?? 0)
    })
    const showRunes = computed(() => runeMost.value > 0)
    // woke: where colours are searchable, the column shows each listing's colours instead.
    const showColours = computed(() => props.filters.socketColours != null)
    const scrollEl = shallowRef<HTMLElement | null>(null)
    const tableWidth = useWidth(scrollEl)

    // A row without a stash or hideout icon keeps its room, so the counts line up.
    // Signed out: merchant rows get a dim door that opens sign-in. Only once
    // the player has signed in here (their login ran out): anyone else
    // shouldn't get a dead door on every merchant row.
    // Set once the app turned out to be signed in: the door then stays away for this item.
    const signedInAnyway = shallowRef(false)
    const needsSignIn = computed(() => personalSignedIn.value && !signedInAnyway.value && travelNeedsSignIn(groupedResults.value))
    const anyIcon = computed(() => groupedResults.value.some(r => !r.hasFee || (!r.isMine && (r.hideoutToken || needsSignIn.value))))
    // A row with a door: hovering anywhere on it slides the door out to read
    // "Travel", over the count beside it. The cell keeps room for that, so it
    // never spills into the next column.
    const anyTravel = computed(() => needsSignIn.value || groupedResults.value.some(r => r.hasFee && r.hideoutToken && !r.isMine))
    // The doors read the trip state and the clock (travel.ts ticks it only when a door changes).
    const door = (token: string) => travelDoor(travelState(token), token, travelNow.value)
    function doorAttrs (token: string) {
      const d = door(token)
      return {
        'class': `w-pc-travel-${d.look}`,
        'disabled': d.look === 'busy' || (d.look === 'wait' && d.count != null),
        'title': d.title,
        'aria-label': d.title,
        'data-travel-door': d.look
      }
    }
    // Each listed pass dims its door on time once it runs out (about 5 minutes after the search).
    watch(groupedResults, rows => { watchTravelPasses(rows.map(r => r.hideoutToken)) }, { immediate: true })
    onUnmounted(() => { watchTravelPasses([]) })
    // A tag or stash icon in the count column leaves less room, so check every listing.
    const otherColumnsWidth = computed(() => {
      const listings = groupedResults.value
      let width = WIDTH_BASE
      if (props.item.stackSize) width += WIDTH_NUMBER_COLUMN
      if (showItemLevel.value) width += WIDTH_NUMBER_COLUMN
      if (props.item.category === 'Gem') width += WIDTH_NUMBER_COLUMN
      if (showQuality.value) width += WIDTH_NUMBER_COLUMN
      if (showSockets.value) width += WIDTH_NUMBER_COLUMN
      if (showSockets.value && showColours.value) width += WIDTH_SOCKET_DOTS
      if (showRunes.value) width += WIDTH_RUNE_CELL + runeMost.value * WIDTH_RUNE
      if (widget.value.showSeller) width += WIDTH_SELLER
      if (listings.some(r => r.corrupted || insight.value.dropped.has(r.id))) width += WIDTH_TAG
      if (listings.some(r => r.corrupted && r.twiceCorrupted)) width += WIDTH_TAG_TWICE
      if (anyIcon.value) width += WIDTH_STASH_ICON
      // A seller with two or more rows gets ×N by the time. Rows depend on this width, so count
      // listings instead: it may leave room for a ×N that merged rows never show, never too little.
      const seen = new Set<string>()
      if (listings.some(r => { if (!r.accountName || r.isMine) return false; if (seen.has(r.accountName)) return true; seen.add(r.accountName); return false })) width += WIDTH_SELLER_COUNT
      for (const col of allColumns.value) {
        const range = localRange(col)
        if (range) width += WIDTH_LOCAL_CHIP + range.length * WIDTH_LOCAL_CHAR
      }
      if (anyTravel.value) width += countSlot.value ? WIDTH_TRAVEL_LABEL_BY_COUNT : WIDTH_TRAVEL_LABEL
      return width
    })
    const columnCap = computed(() => {
      // Text grows with Text size and, in this window, Size (theme.css [data-w-window-sized]).
      const fit = (names: number) => statColumnsThatFit(tableWidth.value, otherColumnsWidth.value + names, textScale.value / 100 * rootFontPx() / 16, allColumns.value.length)
      const cap = fit(0)
      const names = allColumns.value.slice(cap).filter(c => localRange(c)).reduce((n, c) => n + (c.label.length + 1) * WIDTH_LOCAL_CHAR, 0)
      return names ? fit(names) : cap
    })
    const shownColumns = computed(() => allColumns.value.slice(0, columnCap.value))
    const hiddenColumns = computed(() => allColumns.value.slice(columnCap.value))

    // woke: a seller's listings at one price share one row.
    // The trade site orders by its own currency ratios; re-sort what's fetched by
    // poe.ninja's rates so chaos and divine prices interleave by real value.
    // woke: Bulk keeps sellers with two or more copies at a price. Off for each new search.
    const bulk = shallowRef(false)
    const bulkNote = shallowRef('')
    const currency = shallowRef<CurrencyView>('all')
    const currencyNote = shallowRef('')
    // Search bulk asks for it with the search itself; any other search starts with it off.
    let bulkNext = false
    // Bulk as the player last left it, for Try again.
    let bulkWanted = false
    // A new search's listings start on All, Bulk off. The listings a trade wait put back
    // are the same ones: they keep the view they had.
    let viewedResult: unknown = null
    watch(searchResult, (result) => {
      if (!result) return
      if (result === viewedResult) { bulkNext = false; return }
      viewedResult = result
      bulk.value = false
      bulkNote.value = ''
      // The currency chip starts on All too, so a new search shows every listing it found.
      currency.value = 'all'
      currencyNote.value = ''
      if (!result || !bulkNext) return
      bulkNext = false
      toggleBulk()
    })
    // A seller's copies only add up when they'd share a row: same stats, both corrupted or clean.
    const sameKind = (r: PricingResult) => [corruptKind(r), ...allColumns.value.map(col => formatStatValue(statValue(r, col), col))].join('|')
    // woke: the currency chip shows only listings priced in chaos, or in divines. The verdict
    // still reads every listing: what the item is worth doesn't change with the currency asked.
    const currencyChoice = computed(() => hasCurrencyChoice(props.filters.trade.currency))
    const currencyView = computed<CurrencyView>(() => currencyChoice.value ? currency.value : 'all')
    const currencyResults = computed(() => currencyView.value === 'all'
      ? fitResults.value
      : fitResults.value.filter(r => inCurrency(r, currencyView.value)))
    // Listings, not rows: how many the trade site returned in that currency.
    const currencyCount = computed(() => fetchResults.value.filter(r => r != null && fits(r) && inCurrency(r, currencyView.value)).length)
    async function stepCurrency () {
      currency.value = nextCurrencyView(currency.value, undefined, props.filters.trade.currency)
      currencyNote.value = ''
      if (currency.value === 'all') return
      // Too few in that currency: load more pages of the same search, as Bulk does.
      const want = currency.value
      const forSearch = searchResult.value
      const note = await loadMore(() => currency.value !== want || enoughShown())
      if (note && currency.value === want && searchResult.value === forSearch) {
        currencyNote.value = note
        setTimeout(() => { if (currencyNote.value === note) currencyNote.value = '' }, 3000)
      }
    }
    // Loading more pages stops once the table, with Bulk and the currency both applied, has enough.
    function enoughShown () {
      return bulk.value
        ? bulkSellerCount(currencyResults.value, sameKind) >= BULK_ENOUGH
        : currencyResults.value.length >= CURRENCY_ENOUGH
    }
    const tableListings = computed(() => bulk.value
      ? bulkOnly(currencyResults.value, sameKind)
      : currencyResults.value)
    // Keep only loads more pages of the same search until enough show, as Bulk does.
    const keepNote = shallowRef('')
    watch(() => props.item, () => { keepNote.value = '' })
    async function toggleKeepOnly () {
      keepOnly.value = !keepOnly.value
      keepNote.value = ''
      if (!keepOnly.value) return
      const forSearch = searchResult.value
      const note = await loadMore(() => !keepOnly.value || enoughShown())
      if (note && keepOnly.value && searchResult.value === forSearch) {
        keepNote.value = note
        setTimeout(() => { if (keepNote.value === note) keepNote.value = '' }, 3000)
      }
    }
    async function toggleBulk () {
      bulk.value = !bulk.value
      bulkWanted = bulk.value
      bulkNote.value = ''
      if (!bulk.value) return
      const forSearch = searchResult.value
      const note = await loadMore(() => !bulk.value || enoughShown())
      if (note && bulk.value && searchResult.value === forSearch) {
        bulkNote.value = note
        setTimeout(() => { if (bulkNote.value === note) bulkNote.value = '' }, 3000)
      }
    }

    // woke: Pricier. The floor is the priciest listing loaded, as its own amount, never
    // converted: the trade site reads a "chaos or divine" min at its own divine rate,
    // which lags poe.ninja's (price-currency.ts), so a converted floor could skip
    // listings. Chaos searches use the priciest chaos listing, divine-only searches the
    // priciest divine one. Overlap is fine: ids already loaded are dropped. PoE 2: its
    // small unit is the Exalted Orb (trade2's default price is in exalts), so exalt
    // searches use the priciest exalt listing.
    const poe2Prices = isPoe2Data()
    const PRICIER_CURRENCIES = new Set(poe2Prices
      // chaos_divine is what non-gear (waystones, tablets...) starts on: any currency in PoE 2.
      ? ['', 'exalted', 'exalted_divine', 'divine', 'chaos', 'chaos_divine']
      : ['', 'chaos', 'chaos_divine', 'divine'])
    const pricierUnit = () => {
      const cur = props.filters.trade.currency
      return cur === 'divine' ? 'divine' : poe2Prices && cur !== 'chaos' ? 'exalted' : 'chaos'
    }
    const pricierNote = shallowRef('')
    // A floor that brought back only listings already shown: the next click starts above it.
    const pricierPast = shallowRef<number | null>(null)
    watch(searchResult, () => { pricierNote.value = ''; pricierPast.value = null })
    const pricierFloor = computed(() => {
      const unit = pricierUnit()
      const inDivine = unit === 'divine'
      let top = 0
      for (const r of fetchResults.value) {
        if (r && r.priceCurrency === unit && r.priceAmount > top) top = r.priceAmount
      }
      if (!top) return null
      const floor = inDivine ? Math.floor(top * 100) / 100 : Math.floor(top)
      const step = inDivine ? 0.01 : 1
      const past = pricierPast.value
      return past != null && floor <= past ? Math.round((past + step) * 100) / 100 : floor
    })
    // Shown while the search found more than it handed back; listings it handed back but
    // not loaded yet sit above the floor, so the new search finds them again.
    const canPricier = computed(() => !!searchResult.value && sourceCapped.value &&
      !props.stale && pricierFloor.value != null && PRICIER_CURRENCIES.has(props.filters.trade.currency ?? ''))
    const priceText = (n: number) => {
      const u = pricierUnit()
      return u === 'divine' ? `${n} div` : u === 'exalted' ? `${n} ex` : `${n}c`
    }
    async function pricier () {
      const min = pricierFloor.value
      if (min == null) return
      pricierNote.value = ''
      const forSearch = searchResult.value
      const note = await loadPricier(props.filters, props.stats, min)
      if (searchResult.value !== forSearch) return
      if (note === 'none') {
        pricierPast.value = min
        pricierNote.value = `none new from ${priceText(min)}`
      } else if (note) {
        pricierNote.value = note
      }
      if (note) setTimeout(() => { if (pricierNote.value) pricierNote.value = '' }, 4000)
    }

    // woke: Load more ("if i scroll all the way down to a list why not offer to load more"). A
    // row under the last listing loads the next 20 of the same search on a click only, as each
    // page is a trade request. A trade wait shows on the button and counts down. Once all the ids
    // the search handed back are in, the row holds only Pricier (or the trade site) for the rest.
    // No notes beside the buttons.
    const loadingMore = shallowRef(false)
    const moreNote = shallowRef<string | null>(null)
    const { retryIn: moreWaitIn } = useRetryCountdown(moreNote)
    const moreFailed = computed(() => moreNote.value != null && !isRateLimitError(moreNote.value) ? moreNote.value : null)
    watch(searchResult, () => { moreNote.value = null })
    watch(pageNoAnswer, (is) => {
      if (is) moreNote.value = NO_ANSWER
      else if (moreNote.value === NO_ANSWER) moreNote.value = null
    })
    async function loadMoreRows () {
      if (loadingMore.value || fetching.value || moreWaitIn.value > 0) return
      loadingMore.value = true
      moreNote.value = null
      const forSearch = searchResult.value
      try {
        const note = await loadMore(() => false, MORE_PAGES)
        if (note && searchResult.value === forSearch) {
          moreNote.value = note
          // Also under the strip of a newer search: the next page that arrives takes the note away.
          if (note === NO_ANSWER) pageNoAnswer.value = true
        }
      } finally {
        loadingMore.value = false
      }
    }
    // The cheapest 100 are all in, and the search found more than that.
    const moreCapped = computed(() => !morePages.value && sourceCapped.value)
    const moreRow = computed(() => !!searchResult.value && !props.stale && !tableLoading.value &&
      (loadingMore.value || (!fetching.value && (rows.value.length > 0 || moreFailed.value != null) && (morePages.value || moreCapped.value))))
    const moreBatch = computed(() => Math.min(MORE_PAGES * 10, leftToLoad.value))
    const moreTitle = computed(() => moreWaitIn.value > 0
      ? 'The trade site asked Woke to slow down. Loading more is back when this reaches 0.'
      : `Load the next ${moreBatch.value} listings`)

    const rows = computed(() => sortByValue(groupListings(tableListings.value, {
      now: nowMinute.value,
      dropped: insight.value.dropped,
      detail: (r) => {
        // Corrupted and clean copies sell differently, so they keep their own rows.
        const parts: unknown[] = [corruptKind(r)]
        if (props.item.stackSize) parts.push(r.stackSize)
        if (showItemLevel.value) parts.push(r.itemLevel)
        if (props.item.category === 'Gem') parts.push(r.level, r.corruptLevel)
        // A beast's keep chance is its row's tag: keep and plain copies don't share one.
        if (isBeast.value) parts.push(beastKeep(r))
        if (showQuality.value) parts.push(r.quality)
        if (widget.value.showSeller) parts.push(widget.value.showSeller === 'ign' ? r.ign : r.accountName)
        // Different numbers can't share a row: the row only shows one of them.
        for (const col of shownColumns.value) parts.push(formatStatValue(statValue(r, col), col))
        return parts.join('|')
      }
    }), insightOptions.value.divine ? (row) => toChaos(row.lead.priceAmount, row.lead.priceCurrency, insightOptions.value) : null))

    // Fading only helps when something stays bright: a dead market gets a note instead.
    const allStale = computed(() => rows.value.length > 0 && rows.value.every(r => r.band === 'stale'))

    const maxCount = computed(() => Math.max(1, ...rows.value.map(r => r.count)))
    // Counts show from 2 copies; when any row has one, every row keeps the slot.
    const countSlot = computed(() => rows.value.some(r => r.count > 1))
    const anyTwice = computed(() => rows.value.some(r => r.lead.corrupted && r.lead.twiceCorrupted))

    function inRange (row: ListingRow<PricingResult & { listedTimes: number }>) {
      const range = insight.value.range
      const chaos = insight.value.prices.get(row.lead.id)
      return Boolean(range && chaos != null && !row.dropped && chaos >= range.low && chaos <= range.high)
    }

    const tableLoading = computed(() => !slowdown.isReady.value || (fetching.value && !rows.value.length))
    // Each search has its own list, empty until its first page is in.
    const unanswered = computed(() => fetching.value && !fetchResults.value.length ? fetchResults.value : null)
    const listSettled = computed(() => !tableLoading.value && !fetching.value)
    // Listings that arrive fall into place, a little after each other.
    const listBody = shallowRef<HTMLElement | null>(null)
    watch(tableLoading, (now, was) => {
      if (!was || now) return
      nextTick(() => {
        const body = listBody.value
        if (body) settleRows(body.querySelectorAll(':scope > tr:not(.w-pc-yours):not(.w-pc-local-hint)'), new WeakSet(), { ms: 140, stagger: 20, cap: 12, rise: 4 })
      })
    })

    // woke: a filtered list this short suggests a search (Search glows).
    const valdoShort = computed(() => !props.narrow && valdoHiddenCount.value > 0 && !!searchResult.value && !tableLoading.value && fitCount.value < SHORT_LIST)
    const shortList = computed(() => props.narrow != null && !!searchResult.value && !tableLoading.value && fitCount.value < SHORT_LIST)
    // Every listing the search found is loaded: the filter here is exact, a search finds nothing more.
    const allLoaded = computed(() => !!searchResult.value && loadedCount.value >= searchResult.value.total)
    const glow = computed(() => props.dim || (shortList.value && !allLoaded.value))
    watch(glow, (on) => { ctx.emit('glow', on) }, { immediate: true })
    onUnmounted(() => { ctx.emit('glow', false) })
    // The tighter range on a column, for its header.
    function localRange (col: StatColumn): string | null {
      const check = props.narrow?.checks.find(c => c.column.key.slice(c.column.key.indexOf('|')) === col.key.slice(col.key.indexOf('|')))
      if (!check) return null
      const fmt = (n: number) => formatStatValue(n, col)
      if (check.min != null && check.max != null) return `${fmt(check.min)}–${fmt(check.max)}`
      if (check.min != null) return `≥${fmt(check.min)}`
      if (check.max != null) return `≤${fmt(check.max)}`
      return 'has'
    }

    // A new search's loading rows take up what the last results did.
    const skeletonRows = shallowRef(SKELETON_ROWS)
    watch(listSettled, (settled) => { if (settled) skeletonRows.value = Math.max(rows.value.length, 1) })
    watch(() => props.item, () => { skeletonRows.value = SKELETON_ROWS })

    // A new search empties the verdict for a moment. Holding its height keeps the
    // filters under it from jumping up and back down.
    function holdVerdictHeight () {
      for (const slot of [verdictSlot.value, chartSlot.value]) {
        if (slot) slot.style.minHeight = `${slot.offsetHeight}px`
      }
    }
    function releaseVerdictHeight () {
      for (const slot of [verdictSlot.value, chartSlot.value]) {
        if (slot) slot.style.minHeight = ''
      }
    }
    watch(listSettled, (settled) => { if (settled) releaseVerdictHeight() })
    // An error has nothing to keep on screen, and its Retry would use the old filters.
    watch([() => props.stale, error], ([stale, err]) => { if (stale && err) ctx.emit('reset') })
    watch(error, (err) => { if (err) releaseVerdictHeight() })
    watch(limitWait, (wait) => { if (wait) releaseVerdictHeight() })
    // Rows filtered here leave their room, so the window doesn't shrink and grow while you type.
    // The verdict above the mods too: its text changes with what fits, and the mods mustn't move.
    let heldForNarrow = false
    // The listings' height as last drawn. The window above puts its "search again" bar in
    // before this hold runs; in a window as tall as the screen that bar squeezes the list
    // first, so its height right now is already short by the bar.
    let lastScrollHeight = 0
    const scrollSize = typeof ResizeObserver === 'undefined' ? null
      // Not while stale either: the toolbar is swapped for the window's bar then, and the list squeezed.
      : new ResizeObserver(([e]) => { if (!heldForNarrow && !props.stale) lastScrollHeight = (e.target as HTMLElement).offsetHeight })
    watch(scrollEl, (el, old) => { if (old) scrollSize?.unobserve(old); if (el) scrollSize?.observe(el) }, { immediate: true })
    onUnmounted(() => { scrollSize?.disconnect() })
    function holdTableHeight (hold: boolean) {
      // Only undo our own hold: a new search holds the verdict's height itself.
      if (hold === heldForNarrow) return
      heldForNarrow = hold
      for (const el of [scrollEl.value, verdictSlot.value, chartSlot.value]) {
        const h = el === scrollEl.value ? Math.max(el?.offsetHeight ?? 0, lastScrollHeight) : el?.offsetHeight
        if (el) el.style.minHeight = hold ? `${h}px` : ''
      }
    }
    watch(() => props.narrow != null, (on) => { holdTableHeight(on) }, { flush: 'pre' })
    watch(searchResult, () => { if (!props.narrow) holdTableHeight(false) })
    onUnmounted(releaseVerdictHeight)

    // woke: the account whose Listed time is hovered; their rows show the name over the time.
    const sellerHover = shallowRef<string | null>(null)
    // The row under the pointer: anywhere on a repeat seller's row lights their other rows.
    const rowHover = shallowRef<{ key: string, account: string } | null>(null)
    // Rows recompute each minute and on loads: keep the names while that seller is still listed.
    watch(rows, (list) => {
      if (sellerHover.value && !list.some(r => r.lead.accountName === sellerHover.value)) sellerHover.value = null
      if (rowHover.value && !list.some(r => r.key === rowHover.value!.key)) rowHover.value = null
    })
    // A new price check reuses this component, and no mouseleave fires when the
    // window hid under the pointer: the last check's seller mustn't stay lit.
    watch(() => props.item, () => { sellerHover.value = null; rowHover.value = null })
    // A seller who drops to one row stops lighting up.
    watch(() => rowHover.value && sellerRows.value.get(rowHover.value.account), (n) => { if (rowHover.value && (n ?? 0) < 2) rowHover.value = null })
    // woke: sellers with two or more rows, so their rows show it without any pointing.
    const sellerRows = computed(() => {
      const n = new Map<string, number>()
      for (const r of rows.value) {
        if (!r.lead.accountName || r.lead.isMine) continue
        n.set(r.lead.accountName, (n.get(r.lead.accountName) ?? 0) + 1)
      }
      return n
    })
    // Each repeat seller gets one of four colours, in the order they first appear.
    const sellerTone = computed(() => {
      const tone = new Map<string, string>()
      for (const r of rows.value) {
        const name = r.lead.accountName
        if (!name || r.lead.isMine || tone.has(name) || (sellerRows.value.get(name) ?? 0) < 2) continue
        tone.set(name, SELLER_TONES[tone.size % SELLER_TONES.length])
      }
      return tone
    })
    const litSeller = computed(() => sellerHover.value ?? rowHover.value?.account ?? null)
    // PoE 2: a gem row's tooltip is the game's gem tooltip, with its sockets.
    const gemTip = (lead: PricingResult) => isPoe2Data() ? gemListingTip(lead.listedItem, lead.level, lead.quality) : null
    const showRowTip = (e: MouseEvent, row: ListingRow<PricingResult & { listedTimes: number }>) => {
      if (row.lead.tipItem) showTip(e, { kind: 'item', item: row.lead.tipItem, listing: row.lead.listedItem && listingDetail(row.lead.listedItem) })
      else {
        // PoE 2: a gem row gets the game's gem tooltip, with its sockets.
        const gem = gemTip(row.lead)
        const el = e.currentTarget
        if (gem && el instanceof HTMLElement) showRefTipAt(el, gem).catch(() => {})
      }
    }

    function refresh () {
      // Check first: results on screen shouldn't turn into a rate limit error.
      try {
        preventQueueCreation([
          { count: 1, limiters: RATE_LIMIT_RULES.SEARCH },
          { count: 1, limiters: RATE_LIMIT_RULES.FETCH }
        ])
      } catch (err) {
        refreshNote.value = (err as Error).message
        setTimeout(() => { refreshNote.value = '' }, 3000)
        return
      }
      refreshNote.value = ''
      clearTradeCache()
      clearDriverCaches()
      bulkNext = bulk.value
      bulkWanted = bulkNext
      holdVerdictHeight()
      search(props.filters, props.stats)
    }
    // The sign-in door: once signed in, search again so the rows get their travel pass.
    // The window can stay open for minutes: a check of another item since then
    // (this listing unmounted) must not get a search for this one.
    let gone = false
    onUnmounted(() => { gone = true })
    async function signInToTravel () {
      const item = props.item
      const r = await signInForTravel()
      if (gone || props.item !== item || r === 'no') return
      if (r === 'already') signedInAnyway.value = true
      refresh()
    }

    return {
      t,
      listBody,
      sellerHover,
      litSeller,
      sellerRows,
      sellerColour: (lead: PricingResult) => sellerTone.value.get(lead.accountName),
      // Every lit row shows the seller's name beside its time.
      namedRow: (row: ListingRow<PricingResult & { listedTimes: number }>) => !!litSeller.value && row.lead.accountName === litSeller.value,
      whisperCopied,
      // woke: middle-click a listing copies the trade site's whisper.
      copyWhisper (e: MouseEvent, row: ListingRow<PricingResult & { listedTimes: number }>) {
        const text = row.lead.whisper
        if (!text) return
        copyText(text).then(ok => {
          if (!ok) return
          whisperCopied.value = row.key
          setTimeout(() => { if (whisperCopied.value === row.key) whisperCopied.value = null }, 1600)
          toast(`Whisper to ${row.lead.ign} copied`, { anchor: e.currentTarget as Element | null })
        }).catch(() => {})
      },
      enterRow (e: MouseEvent, row: ListingRow<PricingResult & { listedTimes: number }>) {
        showRowTip(e, row)
        const name = row.lead.accountName
        rowHover.value = name && !row.lead.isMine && (sellerRows.value.get(name) ?? 0) > 1 ? { key: row.key, account: name } : null
      },
      leaveRow (row: ListingRow<PricingResult & { listedTimes: number }>) {
        hideTip()
        if (rowHover.value?.key === row.key) rowHover.value = null
      },
      enterSeller (lead: PricingResult) {
        if (!lead.accountName || lead.isMine) return
        sellerHover.value = lead.accountName
        hideTip()
      },
      leaveSeller (e: MouseEvent, row: ListingRow<PricingResult & { listedTimes: number }>) {
        if (sellerHover.value == null) return
        sellerHover.value = null
        // Back on the same row's other cells: its item tooltip returns.
        const tr = (e.currentTarget as HTMLElement | null)?.closest('tr')
        if (tr && row.lead.tipItem && e.relatedTarget instanceof Node && tr.contains(e.relatedTarget)) {
          showTipAt(tr, { kind: 'item', item: row.lead.tipItem, listing: row.lead.listedItem && listingDetail(row.lead.listedItem) })
        }
      },
      gemTip,
      sellerShort: (lead: PricingResult) => lead.accountName.replace(/#\d+$/, ''),
      showSockets,
      strikesAsk,
      showColours,
      socketSummary,
      runeSlots,
      showRunes,
      socketDots,
      ownSocketDots,
      list: searchResult,
      blankSearch,
      listWarnings,
      verdictInsight,
      ninjaFits: computed(() => ninjaFitsSearch(props.item, props.stats, props.filters.corrupted?.search, socketColoursOn(props.filters), props.filters.addedMods)),
      verdictSlot,
      insight,
      insightOptions,
      divine,
      yourUnit: (l: { priceAmount: number, priceCurrency: string }) => yourUnitText(l.priceAmount, l.priceCurrency, insightOptions.value),
      anyYours: computed(() => rows.value.some(r => yourUnitText(r.lead.priceAmount, r.lead.priceCurrency, insightOptions.value) != null)),
      logKey,
      rows,
      rowTitle,
      showRowTip,
      hideTip,
      door,
      doorAttrs,
      travel: (listing: PricingResult) => { if (listing.hideoutToken) travelToHideout(listing.hideoutToken).catch(() => {}) },
      openItemMenu,
      pobMenuRef,
      FIX_TAG,
      skeletonRows,
      COIN_WORD,
      coinFor: (currency: string) => COINS[currency] ? coinSrc(COINS[currency]) : undefined,
      inRange,
      maxCount,
      countSlot,
      anyTwice,
      allStale,
      allInstant: computed(() => rows.value.every(r => r.lead.hasFee)),
      // The stat columns need the bar's room.
      anyIcon,
      anyTravel,
      showCountBar: computed(() => maxCount.value > 1 && !shownColumns.value.length),
      showItemLevel,
      showQuality,
      scrollEl,
      shownColumns,
      hiddenColumns,
      statValue,
      formatStatValue,
      toneClass (listing: PricingResult, col: StatColumn) {
        const tone = statTone(statValue(listing, col), col)
        return tone ? `w-pc-stat-${tone.dir}` : undefined
      },
      toneStyle (listing: PricingResult, col: StatColumn) {
        const tone = statTone(statValue(listing, col), col)
        return tone ? { '--w-pc-stat-k': tone.strength } : undefined
      },
      shownCount,
      countTitle,
      isBeast,
      keepOnly,
      toggleKeepOnly,
      keepNote,
      keepCount,
      keepHiddenCount,
      valdoHiddenCount,
      valdoMarking,
      valdoMarks,
      beastKeep,
      MARK_WORD,
      bulk,
      bulkNote,
      toggleBulk,
      bulkSellers: computed(() => bulkSellerCount(currencyResults.value, sameKind)),
      canPricier,
      pricier,
      leftToLoad,
      morePages,
      loadingMore,
      moreWaitIn,
      moreWaitClock: computed(() => waitClock(moreWaitIn.value)),
      moreFailed,
      moreRow,
      moreTitle,
      loadMoreRows,
      pricierNote,
      pricierTitle: computed(() => pricierFloor.value == null ? ''
        : `The trade site hands back the cheapest 100 at most, and this search found more. Search again from ${priceText(pricierFloor.value)} up and add those listings (one trade search).`),
      currency: currencyView,
      currencyChoice,
      currencyNote,
      currencyCount,
      stepCurrency,
      currencyTitle: computed(() => currencyTitle(currencyView.value, props.filters.trade.currency)),
      // PoE 2: Exalted, Divine, Chaos; PoE 1: Chaos, Divine.
      chipCoins: computed(() => currencyCoins(undefined, props.filters.trade.currency)),
      currencyLabel: computed(() => currencySteps(undefined, props.filters.trade.currency).find(s => s.value === currencyView.value)?.label ?? 'All'),
      currencyWhat: (v: CurrencyView) => currencyWhat(v),
      shortList,
      valdoShort,
      filtering,
      allLoaded,
      localRange,
      loadedCount,
      fitCount,
      statusSlot,
      bulkTitle: computed(() => bulk.value
        ? 'Showing sellers with 2 or more copies at one price. Click to show all.'
        : morePages.value
          ? `Only sellers with 2 or more copies at one price. Loads more listings if fewer than ${BULK_ENOUGH} sellers show (up to ${API_FETCH_LIMIT}).`
          : 'Only sellers with 2 or more copies at one price.'),
      tableLoading,
      unanswered,
      again,
      listSettled,
      // bulk: Search bulk was clicked. (Retry passes its click event, which isn't true.)
      merchantOnly: computed(() => props.filters.trade.merchantOnly && !props.filters.trade.offline),
      // The trade filters are the check's live filters: CheckedItem's watcher on
      // them searches again, so searching here too would send two requests.
      fewWhites: computed(() => {
        const r = props.filters.rarity
        return !!r && !r.disabled && r.value === 'normal' &&
          !!searchResult.value && listSettled.value && !props.stale && searchResult.value.total < FEW_WHITES
      }),
      whiteBase: computed(() => nameAtTier(props.item.info.name, props.filters.mapTier)),
      // The rarity lives on the check's live filters, not on this search's copy.
      searchAnyRarity: () => {
        holdVerdictHeight()
        ctx.emit('any-rarity')
      },
      searchEveryone: () => {
        holdVerdictHeight()
        props.filters.trade.merchantOnly = false
      },
      execSearch: (bulk?: unknown) => {
        bulkNext = bulk === true
        bulkWanted = bulkNext
        holdVerdictHeight()
        search(props.filters, props.stats)
      },
      refresh,
      needsSignIn,
      signingIn: computed(() => travelSignIn.value === 'waiting'),
      SIGN_IN_TITLE,
      signInToTravel,
      refreshNote,
      fetching,
      error,
      retryIn,
      limitWait,
      noAnswer,
      // Asks for what's missing: a search answered in the last few minutes isn't sent again.
      tryAgain: () => {
        bulkNext = bulkWanted
        holdVerdictHeight()
        search(props.filters, props.stats, true)
        // Bulk may need more pages. In line behind the search, so that it goes with it:
        // when that gets no answer or has to wait, or another item is checked.
        if (bulkWanted) loadMore(() => !bulk.value || limitWait.value != null || enoughShown())
      },
      NO_ANSWER,
      limitOld,
      waitIn,
      waitClock: computed(() => waitClock(waitIn.value)),
      waitLeft: computed(() => waitFrom.value > 0 ? `${Math.round(100 * waitIn.value / waitFrom.value)}%` : '0%'),
      rateLimited,
      showSeller: computed(() => widget.value.showSeller),
      makeTradeLink,
      suggestName: () => proposeSearchName(props.item, props.stats, props.filters.mapTier),
      openTradeLink () {
        showBrowser(makeTradeLink())
        ctx.emit('reset')
      }
    }
  }
})
</script>

<style lang="postcss" module>
/* woke: a Valdo listing's rated mod (valdo/skips.ts listingMarks), coloured as the strip's chips. */
.valdoMark {
  display: inline-block; vertical-align: middle; max-width: 20em; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
  margin-left: var(--w-s1); padding: 0 4px; border-radius: var(--w-r-sm); border: 1px solid transparent;
  font-size: var(--w-fs-xs); line-height: calc(14px * var(--w-text-scale, 1));
}
.mark_deadly { color: var(--w-down); border-color: color-mix(in srgb, var(--w-down) 55%, transparent); background: color-mix(in srgb, var(--w-down) 14%, transparent); }
.mark_warn { color: var(--w-warn); border-color: color-mix(in srgb, var(--w-warn) 55%, transparent); background: color-mix(in srgb, var(--w-warn) 14%, transparent); }
.mark_good { color: var(--w-up); border-color: color-mix(in srgb, var(--w-up) 55%, transparent); background: color-mix(in srgb, var(--w-up) 14%, transparent); }
.tableHeading {
  @apply sticky top-0;
  /* woke: above the rows' slid-out travel door and the sticky Yours row. */
  z-index: 2;
  @apply bg-gray-800;
  @apply p-0 m-0;
  white-space: nowrap;

  & > div {
    @apply border-b border-gray-700;
  }
}

.accountStatus {
  display: inline-block;
  flex: none;
  width: 0.375rem;
  height: 0.375rem;
  border-radius: 100%;

  /* &.online {} */
  &.offline { background: var(--w-down); }
  &.afk { background: var(--w-warn); }
}

.stashListing {
  position: relative;
  display: inline-block;

  & > i {
    position: absolute;
    line-height: inherit;
    left: 0;
    right: 0;
    text-align: center;
    text-shadow: 1px 1px 1px black;
  }
}

.stashIcon {
  filter: grayscale(1) opacity(0.5);
  display: inline-block;
  max-width: none;
  width: 1.25rem;
  height: 1.25rem;
  object-fit: contain;
  vertical-align: bottom;
}

.legacyMessage {
  @apply mb-2;
  font-family: var(--w-body);
  font-size: calc(12px * var(--w-text-scale, 1));
  color: var(--w-dim);
}
</style>
