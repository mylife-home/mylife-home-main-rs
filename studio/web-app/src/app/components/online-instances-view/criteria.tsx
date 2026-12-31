import { FunctionComponent } from 'react';
import { styled } from '@mui/material/styles';
import Chip from '@mui/material/Chip';
import LinearProgress from '@mui/material/LinearProgress';
import MenuItem from '@mui/material/MenuItem';
import TextField from '@mui/material/TextField';

import DebouncedTextField from '../lib/debounced-text-field';
import { VersionGroup } from './versions';

export interface CriteriaDefinition {
  text: string;
  type: string | null;
  hardware: string | null;
  capability: string | null;
  followed: string | null; // name of the followed version
  versionGroup: string | null; // key of the only version group to show
}

/** Values found in the instances */
export interface CriteriaOptions {
  types: string[];
  hardwares: string[];
  capabilities: string[];
  versionNames: string[];
}

interface CriteriaProps {
  criteria: CriteriaDefinition;
  onChange: (changes: Partial<CriteriaDefinition>) => void;
  options: CriteriaOptions;
  versionGroups: VersionGroup[]; // empty if no version is followed
  count: number; // shown instances
}

const Root = styled('div')(({ theme }) => ({
  display: 'flex',
  flexWrap: 'wrap',
  alignItems: 'center',
  columnGap: theme.spacing(6),
  rowGap: theme.spacing(1),
  padding: theme.spacing(1, 4),
}));

const Groups = styled('div')(({ theme }) => ({
  display: 'flex',
  flexWrap: 'wrap',
  gap: theme.spacing(2),
}));

const Summary = styled('div')(({ theme }) => ({
  marginLeft: 'auto',
  display: 'flex',
  alignItems: 'center',
  gap: theme.spacing(2),

  '& .MuiLinearProgress-root': {
    width: 160,
  },
}));

const Criteria: FunctionComponent<CriteriaProps> = ({ criteria, onChange, options, versionGroups, count }) => (
  <Root>
    <DebouncedTextField label="Rechercher" sx={{ width: '25ch' }} value={criteria.text} onChange={text => onChange({ text })} />
    <Selector label="Type" emptyLabel="Tous" options={options.types} value={criteria.type} onChange={type => onChange({ type })} />
    <Selector label="Matériel" emptyLabel="Tous" options={options.hardwares} value={criteria.hardware} onChange={hardware => onChange({ hardware })} />
    <Selector label="Fonctionnalité" emptyLabel="Toutes" options={options.capabilities} value={criteria.capability} onChange={capability => onChange({ capability })} />
    <Selector label="Suivre une version" emptyLabel="-" options={options.versionNames} value={criteria.followed} onChange={followed => onChange({ followed, versionGroup: null })} />

    <Groups>
      {versionGroups.map(group => (
        <VersionGroupChip
          key={group.key}
          group={group}
          selected={group.key === criteria.versionGroup}
          onSelect={selected => onChange({ versionGroup: selected ? group.key : null })}
        />
      ))}
    </Groups>

    <Summary>
      {versionGroups.some(group => group.upToDate !== null) ? (
        <Progress groups={versionGroups} />
      ) : (
        <span>{count} {count > 1 ? 'instances' : 'instance'}</span>
      )}
    </Summary>
  </Root>
);

export default Criteria;

interface SelectorProps {
  label: string;
  emptyLabel: string;
  options: string[];
  value: string | null;
  onChange: (value: string | null) => void;
}

const Selector: FunctionComponent<SelectorProps> = ({ label, emptyLabel, options, value, onChange }) => (
  <TextField
    select
    label={label}
    sx={{ width: '20ch' }}
    value={value ?? ''}
    onChange={e => onChange(e.target.value || null)}
    slotProps={{ inputLabel: { shrink: true }, select: { displayEmpty: true } }}
  >
    <MenuItem value="">{emptyLabel}</MenuItem>
    {options.map(option => (
      <MenuItem key={option} value={option}>{option}</MenuItem>
    ))}
  </TextField>
);

const VersionGroupChip: FunctionComponent<{ group: VersionGroup; selected: boolean; onSelect: (selected: boolean) => void }> = ({ group, selected, onSelect }) => (
  <Chip
    size="small"
    variant={selected ? 'filled' : 'outlined'}
    color={group.upToDate === null ? 'default' : group.upToDate ? 'success' : 'warning'}
    label={`${group.key} : ${group.count}`}
    aria-pressed={selected}
    onClick={() => onSelect(!selected)}
  />
);

const Progress: FunctionComponent<{ groups: VersionGroup[] }> = ({ groups }) => {
  const total = groups.reduce((sum, group) => sum + group.count, 0);
  const done = groups.find(group => group.upToDate)?.count ?? 0;

  return (
    <>
      <span>{done} / {total} à jour</span>
      <LinearProgress variant="determinate" color="success" value={100 * done / total} />
    </>
  );
};
