import { FunctionComponent } from 'react';
import { styled } from '@mui/material/styles';
import Chip from '@mui/material/Chip';
import MenuItem from '@mui/material/MenuItem';
import DeleteSweepIcon from '@mui/icons-material/DeleteSweep';
import GetAppIcon from '@mui/icons-material/GetApp';

import CriteriaBar, { CriteriaChips, CriteriaSummary } from '../lib/criteria-bar';
import DebouncedTextField from '../lib/debounced-text-field';
import { ToolbarIconButton, ToolbarMenuIconButton } from '../lib/toolbar';
import { Level, levels, getLevelColor } from './levels';

export interface CriteriaDefinition {
  instance: string;
  name: string;
  message: string;
  levels: number[]; // empty for all levels
}

interface CriteriaProps {
  criteria: CriteriaDefinition;
  onChange: (changes: Partial<CriteriaDefinition>) => void;
  levelCounts: Map<number, number>;
  count: number; // shown lines
  onClear: () => void;
  onDownload: (type: 'csv' | 'jsonl') => void;
}

const Criteria: FunctionComponent<CriteriaProps> = ({ criteria, onChange, levelCounts, count, onClear, onDownload }) => {
  const toggleLevel = (value: number) => {
    const selected = criteria.levels.includes(value);
    onChange({ levels: selected ? criteria.levels.filter(level => level !== value) : [...criteria.levels, value] });
  };

  return (
    <CriteriaBar>
      <DebouncedTextField label="Instance" sx={{ width: '25ch' }} value={criteria.instance} onChange={instance => onChange({ instance })} />
      <DebouncedTextField label="Nom" sx={{ width: '30ch' }} value={criteria.name} onChange={name => onChange({ name })} />
      <DebouncedTextField label="Message" sx={{ width: '30ch' }} value={criteria.message} onChange={message => onChange({ message })} />

      <CriteriaChips>
        {levels.filter(({ value }) => levelCounts.has(value) || criteria.levels.includes(value)).map(level => (
          <LevelChip
            key={level.id}
            size="small"
            variant="outlined"
            level={level}
            selected={criteria.levels.includes(level.value)}
            aria-pressed={criteria.levels.includes(level.value)}
            label={`${level.id.toUpperCase()} : ${levelCounts.get(level.value) ?? 0}`}
            onClick={() => toggleLevel(level.value)}
          />
        ))}
      </CriteriaChips>

      <CriteriaSummary>
        <span>{count} {count > 1 ? 'lignes' : 'ligne'}</span>

        <div>
          <ToolbarIconButton title="Vider la liste" icon={<DeleteSweepIcon />} onClick={onClear} />

          <ToolbarMenuIconButton title="Télécharger les lignes affichées" icon={<GetAppIcon />}>
            <MenuItem onClick={() => onDownload('csv')}>CSV</MenuItem>
            <MenuItem onClick={() => onDownload('jsonl')}>JSONL</MenuItem>
          </ToolbarMenuIconButton>
        </div>
      </CriteriaSummary>
    </CriteriaBar>
  );
};

export default Criteria;

const LevelChip = styled(Chip, { shouldForwardProp: prop => prop !== 'level' && prop !== 'selected' })<{ level: Level; selected: boolean }>(({ theme, level, selected }) => {
  const color = getLevelColor(theme, level);

  return {
    borderColor: color,

    '&, &:hover': selected ? {
      color: theme.palette.common.white,
      backgroundColor: color,
    } : {
      color,
    },
  };
});
