import { FunctionComponent } from 'react';

import CriteriaBar, { CriteriaSelector, CriteriaSummary } from '../lib/criteria-bar';
import DebouncedTextField from '../lib/debounced-text-field';

export interface CriteriaDefinition {
  text: string; // in the name of the component, its instance or its plugin
  instance: string | null;
  plugin: string | null;
  usage: string | null;
}

/** Values found in the components */
export interface CriteriaOptions {
  instances: string[];
  plugins: string[];
  usages: string[];
}

interface CriteriaProps {
  criteria: CriteriaDefinition;
  onChange: (changes: Partial<CriteriaDefinition>) => void;
  options: CriteriaOptions;
  count: number; // shown components
}

const Criteria: FunctionComponent<CriteriaProps> = ({ criteria, onChange, options, count }) => (
  <CriteriaBar>
    <DebouncedTextField label="Rechercher" sx={{ width: '25ch' }} value={criteria.text} onChange={text => onChange({ text })} />
    <CriteriaSelector label="Instance" emptyLabel="Toutes" options={options.instances} value={criteria.instance} onChange={instance => onChange({ instance })} />
    <CriteriaSelector label="Plugin" emptyLabel="Tous" options={options.plugins} value={criteria.plugin} onChange={plugin => onChange({ plugin })} />
    <CriteriaSelector label="Utilisation" emptyLabel="Toutes" options={options.usages} value={criteria.usage} onChange={usage => onChange({ usage })} />

    <CriteriaSummary>
      <span>{count} {count > 1 ? 'composants' : 'composant'}</span>
    </CriteriaSummary>
  </CriteriaBar>
);

export default Criteria;
