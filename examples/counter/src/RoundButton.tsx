type Props = {
  label: string;
  onPress: () => void;
};

export default function RoundButton({ label, onPress }: Props) {
  return (
    <button className="round" onClick={onPress}>
      {label}
    </button>
  );
}
