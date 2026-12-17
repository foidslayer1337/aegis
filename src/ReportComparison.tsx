import { ArrowLeftRight, Download } from 'lucide-react'
import { bytes, percent } from './model'
import { bytesPerObservedHour, localDate, reportDifference, summarizeRows, type Bucket, type Slot } from './periods'
import type { L } from './charts'

type Props={
  current:Slot[];previous:Slot[];rows:Bucket[];baseline:Bucket[];pending:boolean
  error:string;busy:boolean;save:()=>void;t:L
}
const duration=(ms:number)=>{
  if(ms<60_000)return Math.floor(ms/1000)+' s'
  return Math.floor(ms/3_600_000)+' h '+Math.floor(ms/60_000)%60+' min'
}
const range=(slots:Slot[])=>{
  const first=localDate(slots[0].start),last=localDate(slots[slots.length-1].end-1)
  return first===last?first:first+' — '+last
}

export function ReportComparison({current,previous,rows,baseline,pending,error,busy,save,t}:Props){
  const now=summarizeRows(rows),before=summarizeRows(baseline)
  const data=rows.length&&baseline.length
  const pp=t(' p.p.',' pp')
  const hourly=(value:number|null)=>value===null?'—':bytes(value)+'/h'
  const metrics:{
    id:string;label:string;current:number|null;previous:number|null
    format:(value:number|null)=>string;change:(value:number)=>string
  }[]=[
    {id:'rx',label:t('Pobrano','Received'),current:now.rx,previous:before.rx,format:bytes,change:bytes},
    {id:'tx',label:t('Wysłano','Sent'),current:now.tx,previous:before.tx,format:bytes,change:bytes},
    {id:'rx-hour',label:t('Pobrano na godzinę pomiaru','Received per observed hour'),
      current:bytesPerObservedHour(now.rx,now.duration),previous:bytesPerObservedHour(before.rx,before.duration),format:hourly,change:hourly},
    {id:'tx-hour',label:t('Wysłano na godzinę pomiaru','Sent per observed hour'),
      current:bytesPerObservedHour(now.tx,now.duration),previous:bytesPerObservedHour(before.tx,before.duration),format:hourly,change:hourly},
    ...(['cpu','ram','gpu'] as const).map(id=>({
      id,label:id.toUpperCase()+' · '+t('średnia','mean'),current:now[id],previous:before[id],
      format:percent,change:(value:number)=>value.toFixed(1)+pp
    })),
    {id:'tcp',label:t('TCP · najwyższy odczyt','TCP · peak reading'),current:now.tcp,previous:before.tcp,
      format:value=>value===null?'—':String(value),change:String}
  ]
  return <section className="card info reportComparison" data-report-comparison>
    <div className="title">
      <h2><ArrowLeftRight/>{t('Porównanie okresów','Period comparison')}</h2>
      <button className="action" data-comparison-export disabled={!data||pending||busy||!(now.samples+before.samples)}
        onClick={save}><Download/>{t('CSV obu okresów','CSV for both periods')}</button>
    </div>
    {!current.length||!previous.length?<p>{t('Brak prawidłowego wcześniejszego okresu.','No valid preceding period.')}</p>:
      error?<p role="alert">{error}</p>:
      pending?<p role="status">{t('Odczyt okresów…','Reading both periods…')}</p>:
      !data?<p>{t('Brak odczytu porównania.','Comparison unavailable.')}</p>:<>
      <div className="comparisonPeriods">
        <div><small>{t('Wybrany okres','Selected period')}</small><strong>{range(current)}</strong>
          <span>{now.samples} {t('próbek','samples')} · {t('Pomiar transferu','Volume coverage')} {duration(now.duration)}</span></div>
        <div><small>{t('Poprzedni okres','Preceding period')}</small><strong>{range(previous)}</strong>
          <span>{before.samples} {t('próbek','samples')} · {t('Pomiar transferu','Volume coverage')} {duration(before.duration)}</span></div>
      </div>
      {(!now.samples||!before.samples)&&<p role="status">{t('W co najmniej jednym okresie brakuje zapisanych próbek. Różnice wymagają danych z obu okresów.','At least one period has no saved samples. Differences require data in both periods.')}</p>}
      <div className="scroll" tabIndex={0} role="region" aria-label={t('Tabela porównania','Comparison table')}>
        <table><thead><tr>
          <th scope="col">{t('Wskaźnik','Metric')}</th><th scope="col">{t('Wybrany','Selected')}</th>
          <th scope="col">{t('Poprzedni','Preceding')}</th><th scope="col">{t('Różnica','Difference')}</th>
        </tr></thead><tbody>
          {metrics.map(m=>{
            const diff=reportDifference(m.current,m.previous)
            const sign=diff===null||diff===0?'':diff>0?'+':'−'
            return <tr key={m.id} data-comparison-metric={m.id}>
              <th scope="row">{m.label}</th><td>{m.format(m.current)}</td><td>{m.format(m.previous)}</td>
              <td>{diff===null?'—':sign+m.change(Math.abs(diff))}</td>
            </tr>
          })}
        </tbody></table>
      </div>
      <p>{t('Okresy mają tyle samo dni lokalnych. Godziny pomiaru mogą się różnić. Transfer na godzinę korzysta z zarejestrowanego czasu, a średnie obciążenia z dostępnych próbek.','Periods have the same number of local calendar days. Observation times can differ. Hourly traffic uses the recorded duration and resource means use available samples.')}</p>
    </>}
  </section>
}
