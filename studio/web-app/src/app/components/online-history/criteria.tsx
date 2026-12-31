import { FunctionComponent } from 'react';
import Checkbox from '@mui/material/Checkbox';
import Chip from '@mui/material/Chip';
import FormControlLabel from '@mui/material/FormControlLabel';

import CriteriaBar, { CriteriaChips, CriteriaSelector, CriteriaSummary } from '../lib/criteria-bar';
import DebouncedTextField from '../lib/debounced-text-field';
import { Subject, SUBJECTS } from './types';

export interface CriteriaDefinition {
  text: string; // in the name of the instance, the component or the state
  instance: string | null;
  component: string | null;
  subjects: Subject[]; // empty for all
  unchanged: boolean; // also show the values received again without a change
}

/** Values found in the history */
export interface CriteriaOptions {
  instances: string[];
  components: string[];
}

interface CriteriaProps {
  criteria: CriteriaDefinition;
  onChange: (changes: Partial<CriteriaDefinition>) => void;
  options: CriteriaOptions;
  subjectCounts: Map<Subject, number>;
  count: number; // shown lines
}

const Criteria: FunctionComponent<CriteriaProps> = ({ criteria, onChange, options, subjectCounts, count }) => {
  const { subjects } = criteria;

  const toggleSubject = (id: Subject) => {
    onChange({ subjects: subjects.includes(id) ? subjects.filter(subject => subject !== id) : [...subjects, id] });
  };

  return (
    <CriteriaBar>
      <DebouncedTextField label="Rechercher" sx={{ width: '25ch' }} value={criteria.text} onChange={text => onChange({ text })} />
      <CriteriaSelector label="Instance" emptyLabel="Toutes" options={options.instances} value={criteria.instance} onChange={instance => onChange({ instance })} />
      <CriteriaSelector label="Composant" emptyLabel="Tous" options={options.components} value={criteria.component} onChange={component => onChange({ component })} />

      <CriteriaChips>
        {SUBJECTS.map(({ id, label }) => (
          <Chip
            key={id}
            size="small"
            variant={subjects.includes(id) ? 'filled' : 'outlined'}
            color={subjects.includes(id) ? 'primary' : 'default'}
            aria-pressed={subjects.includes(id)}
            label={`${label} : ${subjectCounts.get(id) ?? 0}`}
            onClick={() => toggleSubject(id)}
          />
        ))}
      </CriteriaChips>

      <FormControlLabel
        control={<Checkbox size="small" checked={criteria.unchanged} onChange={e => onChange({ unchanged: e.target.checked })} />}
        label="Valeurs inchangées"
        slotProps={{ typography: { variant: 'body2' } }}
      />

      <CriteriaSummary>
        <span>{count} {count > 1 ? 'lignes' : 'ligne'}</span>
      </CriteriaSummary>
    </CriteriaBar>
  );
};

export default Criteria;
