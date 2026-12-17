import { useState, useLayoutEffect, useRef, type KeyboardEvent } from 'react'
import { ArrowDown, ArrowRight, ArrowUp, CornerDownLeft, Search, X, type LucideIcon } from 'lucide-react'
import type { L } from './charts'
import { moveSelection } from './commands'

export type MenuItem = {
  id: string
  label: string
  icon: LucideIcon
  hints?: string
  context?: string
  run: () => void
}

export function CommandMenu({t, search, update, items, close}: {
  t: L; search: string; update: (value: string) => void; items: MenuItem[]; close: () => void
}) {
  const dialog = useRef<HTMLDialogElement>(null)
  const input = useRef<HTMLInputElement>(null)
  const [picked, select] = useState<string>()
  const index = Math.max(0, items.findIndex(item => item.id === picked))

  useLayoutEffect(() => {
    const modal = dialog.current
    const opener = document.activeElement
    modal?.showModal()
    input.current?.focus()
    return () => {
      modal?.close()
      if (opener instanceof HTMLElement && opener.isConnected) opener.focus({preventScroll:true})
    }
  }, [])

  const pick = (n: number) => {
    select(items[n]?.id)
    dialog.current?.querySelector('#command-option-'+n)?.scrollIntoView({block:'nearest'})
  }
  const key = (event: KeyboardEvent<HTMLInputElement>) => {
    if (event.nativeEvent.isComposing || event.altKey || event.ctrlKey || event.metaKey) return
    if (event.key === 'Escape') {
      event.preventDefault()
      close()
      return
    }
    if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      event.preventDefault()
      pick(moveSelection(index, event.key === 'ArrowDown' ? 1 : -1, items.length))
    }
  }

  return <dialog className="commandDialog" ref={dialog} aria-labelledby="command-title"
    onCancel={event => { event.preventDefault(); close() }}
    onClick={event => { if (event.target === dialog.current) close() }}>
    <div className="palette">
      <h2 id="command-title">{t('Przejdź do widoku lub wyszukaj','Jump to a view or search')}</h2>
      <form onSubmit={event => { event.preventDefault(); items[index]?.run() }}>
        <Search aria-hidden="true"/>
        <input ref={input} value={search} type="search" autoComplete="off" role="combobox"
          aria-label={t('Szukaj','Search')} aria-expanded="true" aria-controls="command-results"
          aria-autocomplete="list" aria-activedescendant={items.length ? 'command-option-'+index : undefined}
          placeholder={t('np. tcp, dns, pid:1234','e.g. tcp, dns, pid:1234')}
          onKeyDown={key} onChange={event => { select(undefined); update(event.target.value) }}/>
        <button type="button" className="icon" aria-label={t('Zamknij wyszukiwanie','Close search')} onClick={close}><X/></button>
      </form>
      <div id="command-results" className="commandResults" role="listbox" aria-label={t('Wyniki','Results')}>
        {items.map(({id,label,context,icon:Icon,run},i) =>
          <button key={id} id={'command-option-'+i} type="button" role="option" aria-selected={i===index}
            tabIndex={-1} onPointerMove={() => select(id)} onClick={run}>
            <Icon aria-hidden="true"/>
            <span>{label}{context && <small>{context}</small>}</span>
            <ArrowRight aria-hidden="true"/>
          </button>)}
      </div>
      {!items.length && <p className="commandEmpty">{t('Brak pasujących widoków i akcji.','No matching views or actions.')}</p>}
      <div className="commandHints">
        <span><kbd><ArrowUp/><ArrowDown/></kbd> {t('Wybierz','Select')}</span>
        <span><kbd><CornerDownLeft/></kbd> {t('Otwórz','Open')}</span>
        <span><kbd>Esc</kbd> {t('Zamknij','Close')}</span>
      </div>
    </div>
  </dialog>
}
